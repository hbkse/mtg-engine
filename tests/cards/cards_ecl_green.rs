//! Behaviour tests for the green Lorwyn Eclipsed (ECL) cards, on both faces
//! of a double-faced card.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Aurora Awakener: "Vivid — When this creature enters, reveal cards from
/// the top of your library until you reveal X permanent cards, where X is
/// the number of colors among permanents you control. Put any number of
/// those permanent cards onto the battlefield, then put the rest of the
/// revealed cards on the bottom of your library in a random order."
#[test]
fn aurora_awakener_reveals_x_permanents_and_puts_any_onto_the_battlefield() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .hand(P0, &[AURORA_AWAKENER])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(
            P0,
            &[LIGHTNING_BOLT, SERRA_ANGEL, FOREST, BEAR_CUB, BEAR_CUB],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURORA_AWAKENER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // White and green: two permanent cards (the Angel and the Forest).
    let angel = s.player(P0).library[1];
    let forest = s.player(P0).library[2];
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![angel, forest]),
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4, "the Bolt and the Forest on the bottom");
    assert_eq!(s.object(library[0]).unwrap().card.name, "Bear Cub");
}

const TRYSTAN: OracleId = TRYSTAN_CALLOUS_CULTIVATOR_TRYSTAN_PENITENT_CULLER;

fn cast_trystan(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[TRYSTAN])
        .library(P0, library)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRYSTAN, vec![], Payment::from_pool()));
    resolve_top(&s)
}

#[test]
fn trystan_mills_three_and_gains_life_with_an_elf_in_the_graveyard() {
    let s = cast_trystan(&[FOREST, LLANOWAR_ELVES, FOREST, FOREST]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn trystan_gains_no_life_without_an_elf_in_the_graveyard() {
    let s = cast_trystan(&[FOREST, FOREST, FOREST, LLANOWAR_ELVES]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).life, 20);
}

/// Trystan (front face up) and a Swamp to pay with, just before P0's
/// first main phase.
fn before_main(transformed: bool) -> GameState {
    let sc = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[SWAMP, FOREST])
        .library(P0, &[LLANOWAR_ELVES, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST]);
    let sc = if transformed {
        sc.battlefield_transformed(P0, &[TRYSTAN])
    } else {
        sc.battlefield(P0, &[TRYSTAN])
    };
    sc.build()
}

#[test]
fn trystan_transforms_at_the_first_main_phase_if_you_pay_and_the_back_face_drains() {
    let s = before_main(false);
    let trystan = s.find_on_battlefield(P0, &TRYSTAN).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[swamp])));
    assert_eq!(face_name(&s, trystan), "Trystan, Penitent Culler");
    // Rule 701.27f: it transformed into Trystan, Penitent Culler.
    let s = resolve_top(&s);
    let elf = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![elf]);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.object(exiled(&s, &LLANOWAR_ELVES)).unwrap().zone,
        Zone::Exile
    );
}

#[test]
fn trystan_doesnt_transform_if_you_dont_pay() {
    let s = before_main(false);
    let trystan = s.find_on_battlefield(P0, &TRYSTAN).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(face_name(&s, trystan), "Trystan, Callous Cultivator");
    assert!(s.stack.is_empty());
}

#[test]
fn trystan_penitent_culler_drains_only_if_an_elf_was_exiled() {
    // "If you do": without an Elf card in the graveyard, nothing is exiled
    // and nobody loses life.
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[TRYSTAN, SWAMP])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST])
        .build();
    let trystan = s.find_on_battlefield(P0, &TRYSTAN).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[swamp])));
    assert_eq!(face_name(&s, trystan), "Trystan, Penitent Culler");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn trystan_penitent_culler_transforms_back_for_g() {
    // Rule 701.27f: transforming into Trystan, Callous Cultivator triggers
    // its first ability too.
    let s = before_main(true);
    let trystan = s.find_on_battlefield(P0, &TRYSTAN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[forest])));
    assert_eq!(face_name(&s, trystan), "Trystan, Callous Cultivator");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).life, 22, "an Elf card was milled");
}

/// Celestial Reunion with X = 2: two Llanowar Elves to behold, and a
/// library of an Elf and a Bear.
fn celestial_reunion() -> GameState {
    Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES, LLANOWAR_ELVES])
        .hand(P0, &[CELESTIAL_REUNION])
        .library(P0, &[LLANOWAR_ELVES, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build()
}

/// Casts Celestial Reunion (X = 2) with these additional costs, and
/// resolves it choosing `found` from the library.
fn reunite(s: &GameState, extra: Vec<AdditionalCost>, found: &OracleId) -> GameState {
    let card = s.find_in_hand(P0, &CELESTIAL_REUNION).unwrap();
    let s = apply(
        s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment {
                additional: extra,
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let found = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id.as_ref() == Some(found))
        .unwrap();
    choose(&s, P0, vec![found])
}

fn paid(s: &GameState, creature_type: &str) -> Vec<AdditionalCost> {
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    vec![
        AdditionalCost::OptionalCost,
        AdditionalCost::CreatureType(creature_type.into()),
        AdditionalCost::Behold(elves[0]),
        AdditionalCost::Behold(elves[1]),
    ]
}

/// "If this spell's additional cost was paid and the revealed card is the
/// chosen type, put that card onto the battlefield instead."
#[test]
fn celestial_reunion_puts_a_card_of_the_chosen_type_onto_the_battlefield() {
    let s = celestial_reunion();

    let s = reunite(&s, paid(&s, "Elf"), &LLANOWAR_ELVES);

    assert_eq!(s.find_all_on_battlefield(P0, &LLANOWAR_ELVES).len(), 3);
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_none());
}

#[test]
fn celestial_reunion_puts_the_card_into_hand_otherwise() {
    let s = celestial_reunion();
    // The cost unpaid: the Elf goes to hand.
    let unpaid = reunite(&s, vec![], &LLANOWAR_ELVES);
    assert!(unpaid.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    // Paid, but the card found isn't the chosen type.
    let other = reunite(&s, paid(&s, "Elf"), &BEAR_CUB);
    assert!(other.find_in_hand(P0, &BEAR_CUB).is_some());
    // Two creatures of the chosen type must be beheld.
    let card = s.find_in_hand(P0, &CELESTIAL_REUNION).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment {
                    additional: paid(&s, "Bear"),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Casts `card` from P0's hand paying from the pool, with these targets,
/// and resolves it (the spell only, not what it triggers).
fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Casts `card` from P0's hand paying from the pool plus these additional
/// costs, and resolves it.
fn cast_with(s: &GameState, card: &OracleId, additional: Vec<AdditionalCost>) -> GameState {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    resolve_top(&cast(s, P0, card, vec![], payment))
}

/// Answers the targets of a trigger if it asks for them.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Assert Perfection: "Target creature you control gets +1/+0 until end of
/// turn. It deals damage equal to its power to up to one target creature an
/// opponent controls."
#[test]
fn assert_perfection_pumps_then_bites() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[STING_SLINGER])
        .hand(P0, &[ASSERT_PERFECTION])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let slinger = s.find_on_battlefield(P1, &STING_SLINGER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ASSERT_PERFECTION,
            vec![Target::Object(slinger), Target::Unchosen],
            Payment::from_pool()
        )
        .is_err(),
        "the first target is a creature you control"
    );
    let bitten = cast_and_settle(
        &s,
        &ASSERT_PERFECTION,
        vec![Target::Object(cub), Target::Object(slinger)],
    );
    assert!(
        bitten.find_in_graveyard(P1, &STING_SLINGER).is_some(),
        "3 damage from the pumped Cub"
    );
    assert_eq!(bitten.power(cub), Some(3));

    let alone = cast_and_settle(
        &s,
        &ASSERT_PERFECTION,
        vec![Target::Object(cub), Target::Unchosen],
    );
    assert_eq!(alone.power(cub), Some(3));
    assert!(alone.find_on_battlefield(P1, &STING_SLINGER).is_some());
}

/// Bloom Tender: "Vivid — {T}: For each color among permanents you
/// control, add one mana of that color."
#[test]
fn bloom_tender_adds_one_mana_of_each_color_among_your_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOM_TENDER, SAVANNAH_LIONS, MOUNTAIN])
        .battlefield(P1, &[STING_SLINGER])
        .build();
    let tender = s.find_on_battlefield(P0, &BLOOM_TENDER).unwrap();
    let s = activate(&s, P0, tender, 0, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::White), 1);
    assert_eq!(pool.total(), 2, "no red: the opponent's permanent");
}

/// Blossoming Defense: "Target creature you control gets +2/+2 and gains
/// hexproof until end of turn."
#[test]
fn blossoming_defense_pumps_and_grants_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[STING_SLINGER])
        .hand(P0, &[BLOSSOMING_DEFENSE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let slinger = s.find_on_battlefield(P1, &STING_SLINGER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLOSSOMING_DEFENSE,
            vec![Target::Object(slinger)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_and_settle(&s, &BLOSSOMING_DEFENSE, vec![Target::Object(cub)]);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
}

/// Bristlebane Battler: "Trample, ward {2}"; "This creature enters with
/// five -1/-1 counters on it."; "Whenever another creature you control
/// enters while this creature has a -1/-1 counter on it, remove a -1/-1
/// counter from this creature."
#[test]
fn bristlebane_battler_sheds_a_counter_as_each_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[BRISTLEBANE_BATTLER, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_and_settle(&s, &BRISTLEBANE_BATTLER, vec![]);
    let battler = s.find_on_battlefield(P0, &BRISTLEBANE_BATTLER).unwrap();
    assert_eq!((s.power(battler), s.toughness(battler)), (Some(1), Some(1)));
    assert!(s.has_keyword(battler, Keyword::Trample));
    let s = cast_and_settle(&s, &LLANOWAR_ELVES, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(battler)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        4
    );
    assert_eq!(s.power(battler), Some(2));
}

#[test]
fn bristlebane_battler_doesnt_trigger_without_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BRISTLEBANE_BATTLER])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_and_settle(&s, &LLANOWAR_ELVES, vec![]);
    assert!(s.stack.is_empty());
}

/// Bristlebane Outrider: "This creature can't be blocked by creatures with
/// power 2 or less."
#[test]
fn bristlebane_outrider_cant_be_blocked_by_power_two_or_less() {
    let s = Scenario::new()
        .battlefield(P0, &[BRISTLEBANE_OUTRIDER])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let outrider = s.find_on_battlefield(P0, &BRISTLEBANE_OUTRIDER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[outrider], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: outrider,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(cub).is_err());
    assert!(with(angel).is_ok());
}

/// Bristlebane Outrider: "As long as another creature entered the
/// battlefield under your control this turn, this creature gets +2/+0."
#[test]
fn bristlebane_outrider_gets_two_power_once_another_creature_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[BRISTLEBANE_OUTRIDER])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let outrider = s.find_on_battlefield(P0, &BRISTLEBANE_OUTRIDER).unwrap();
    assert_eq!(s.power(outrider), Some(3));
    let s = cast_and_settle(&s, &LLANOWAR_ELVES, vec![]);
    assert_eq!(
        (s.power(outrider), s.toughness(outrider)),
        (Some(5), Some(5))
    );
}

/// "Entered the battlefield under your control" is who controlled the
/// creature as it entered (rule 110.2): one given away afterwards still
/// counts.
#[test]
fn bristlebane_outrider_counts_a_creature_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BRISTLEBANE_OUTRIDER])
        .hand(P0, &[LLANOWAR_ELVES, HARMLESS_OFFERING])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let outrider = s.find_on_battlefield(P0, &BRISTLEBANE_OUTRIDER).unwrap();
    let s = cast_and_settle(&s, &LLANOWAR_ELVES, vec![]);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = give_away(&s, P0, elves);
    assert_eq!(s.power(outrider), Some(5));
}

#[test]
fn bristlebane_outrider_ignores_its_own_entering_and_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[DAWNS_LIGHT_ARCHER])
        .hand(P0, &[BRISTLEBANE_OUTRIDER])
        .hand(P1, &[DAWNS_LIGHT_ARCHER])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Green, 3)
        .build();
    let s = cast_and_settle(&s, &BRISTLEBANE_OUTRIDER, vec![]);
    let outrider = s.find_on_battlefield(P0, &BRISTLEBANE_OUTRIDER).unwrap();
    assert_eq!(s.power(outrider), Some(3), "itself entering doesn't count");
    // The opponent flashes in a creature: not under your control.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &DAWNS_LIGHT_ARCHER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P1, &DAWNS_LIGHT_ARCHER).len(), 2);
    assert_eq!(s.power(outrider), Some(3));
}

/// Champions of the Perfect: "As an additional cost to cast this spell,
/// behold an Elf and exile it."; "Whenever you cast a creature spell, draw
/// a card."; "When this creature leaves the battlefield, return the exiled
/// card to its owner's hand."
#[test]
fn champions_of_the_perfect_draws_on_creature_spells_and_returns_the_beheld_elf() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                CHAMPIONS_OF_THE_PERFECT,
                LLANOWAR_ELVES,
                BEAR_CUB,
                GIANT_GROWTH,
            ],
        )
        .hand(P1, &[UNSUMMON])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 7)
        .mana(P1, ManaType::Blue, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &CHAMPIONS_OF_THE_PERFECT,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "must behold an Elf"
    );
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CHAMPIONS_OF_THE_PERFECT,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Behold(bear)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "a Bear isn't an Elf"
    );
    let elf = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let s = cast_with(
        &s,
        &CHAMPIONS_OF_THE_PERFECT,
        vec![AdditionalCost::Behold(elf)],
    );
    let champions = s
        .find_on_battlefield(P0, &CHAMPIONS_OF_THE_PERFECT)
        .unwrap();
    exiled(&s, &LLANOWAR_ELVES);
    // A noncreature spell draws nothing; a creature spell draws a card.
    let s = cast_and_settle(&s, &GIANT_GROWTH, vec![Target::Object(champions)]);
    assert!(s.stack.is_empty());
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the draw trigger over the Cub");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    // It leaves the battlefield: the Elf returns to hand.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![Target::Object(champions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_hand(P0, &CHAMPIONS_OF_THE_PERFECT).is_some());
}

/// Chomping Changeling: "Changeling"; "When this creature enters, destroy
/// up to one target artifact or enchantment."
#[test]
fn chomping_changeling_destroys_up_to_one_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .hand(P0, &[CHOMPING_CHANGELING])
        .mana(P0, ManaType::Green, 3)
        .build();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_and_settle(&s, &CHOMPING_CHANGELING, vec![]);
    let changeling = s.find_on_battlefield(P0, &CHOMPING_CHANGELING).unwrap();
    let c = s.characteristics(changeling).unwrap();
    assert!(
        c.has_subtype("Elf") && c.has_subtype("Kithkin"),
        "every type"
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let destroyed = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pacifism)]));
    assert!(destroyed.find_in_graveyard(P1, &PACIFISM).is_some());
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.find_on_battlefield(P1, &PACIFISM).is_some());
}

/// Crossroads Watcher: "Trample"; "Whenever another creature you control
/// enters, this creature gets +1/+0 until end of turn."
#[test]
fn crossroads_watcher_gets_one_power_as_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[CROSSROADS_WATCHER])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let watcher = s.find_on_battlefield(P0, &CROSSROADS_WATCHER).unwrap();
    assert!(s.has_keyword(watcher, Keyword::Trample));
    let s = resolve_top(&cast_and_settle(&s, &LLANOWAR_ELVES, vec![]));
    assert_eq!((s.power(watcher), s.toughness(watcher)), (Some(4), Some(3)));
}

/// Dawn's Light Archer: "Flash"; "Reach".
#[test]
fn dawns_light_archer_has_flash_and_reach() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DAWNS_LIGHT_ARCHER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast_and_settle(&s, &DAWNS_LIGHT_ARCHER, vec![]);
    let archer = s.find_on_battlefield(P0, &DAWNS_LIGHT_ARCHER).unwrap();
    assert!(s.has_keyword(archer, Keyword::Reach));
}

/// Dundoolin Weaver: "When this creature enters, if you control three or
/// more creatures, return target permanent card from your graveyard to your
/// hand."
#[test]
fn dundoolin_weaver_returns_a_permanent_card_with_three_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .graveyard(P0, &[FOREST, LIGHTNING_BOLT])
        .hand(P0, &[DUNDOOLIN_WEAVER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_and_settle(&s, &DUNDOOLIN_WEAVER, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bolt)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(forest)]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn dundoolin_weaver_does_nothing_with_fewer_than_three_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .graveyard(P0, &[FOREST])
        .hand(P0, &[DUNDOOLIN_WEAVER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &DUNDOOLIN_WEAVER, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Formidable Speaker: "When this creature enters, you may discard a card.
/// If you do, search your library for a creature card, reveal it, put it
/// into your hand, then shuffle."
#[test]
fn formidable_speaker_discards_to_tutor_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FORMIDABLE_SPEAKER, FOREST])
        .library(P0, &[ISLAND, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_and_settle(&s, &FORMIDABLE_SPEAKER, vec![]));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();

    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(declined.player(P0).library.len(), 3);

    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Serra Angel")
        .unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![angel], "creature cards only"),
        other => panic!("expected the search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Formidable Speaker: "{1}, {T}: Untap another target permanent."
#[test]
fn formidable_speaker_untaps_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[FORMIDABLE_SPEAKER, FOREST])
        .battlefield_tapped(P0, &[SERRA_ANGEL])
        .build();
    let speaker = s.find_on_battlefield(P0, &FORMIDABLE_SPEAKER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, speaker, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            speaker,
            index,
            vec![Target::Object(speaker)],
            Payment::tap(&[forest])
        )
        .is_err(),
        "another permanent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            speaker,
            index,
            vec![Target::Object(angel)],
            Payment::tap(&[forest]),
        )
        .unwrap(),
    );
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.object(speaker).unwrap().tapped);
}

/// Gilt-Leaf's Embrace: "Flash"; "Enchant creature"; "When this Aura
/// enters, enchanted creature gains trample and indestructible until end of
/// turn."; "Enchanted creature gets +2/+0."
#[test]
fn gilt_leafs_embrace_grants_trample_and_indestructible_and_two_power() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GILT_LEAFS_EMBRACE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Flash: cast on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast_and_settle(
        &s,
        &GILT_LEAFS_EMBRACE,
        vec![Target::Object(cub)],
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(2)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
}

/// Great Forest Druid: "{T}: Add one mana of any color."
#[test]
fn great_forest_druid_adds_one_mana_of_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_FOREST_DRUID])
        .build();
    let druid = s.find_on_battlefield(P0, &GREAT_FOREST_DRUID).unwrap();
    let s = activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Luminollusk: "Deathtouch"; "Vivid — When this creature enters, you gain
/// life equal to the number of colors among permanents you control."
#[test]
fn luminollusk_gains_life_for_each_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, STING_SLINGER])
        .hand(P0, &[LUMINOLLUSK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_and_settle(&s, &LUMINOLLUSK, vec![]));
    assert_eq!(s.player(P0).life, 23, "white, red and green");
    let mollusk = s.find_on_battlefield(P0, &LUMINOLLUSK).unwrap();
    assert!(s.has_keyword(mollusk, Keyword::Deathtouch));
}

/// Lys Alana Dignitary: "As an additional cost to cast this spell, behold
/// an Elf or pay {2}."
#[test]
fn lys_alana_dignitary_beholds_an_elf_or_costs_two_more() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, LLANOWAR_ELVES])
        .hand(P0, &[LYS_ALANA_DIGNITARY])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let elf = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LYS_ALANA_DIGNITARY,
            vec![],
            Payment::tap(&forests[..2])
        )
        .is_err()
    );
    let beheld = Payment {
        additional: vec![AdditionalCost::Behold(elf)],
        ..Payment::tap(&forests[..2])
    };
    let s1 = resolve_top(&cast(&s, P0, &LYS_ALANA_DIGNITARY, vec![], beheld));
    assert!(s1.find_on_battlefield(P0, &LYS_ALANA_DIGNITARY).is_some());
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &LYS_ALANA_DIGNITARY,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s2.find_on_battlefield(P0, &LYS_ALANA_DIGNITARY).is_some());
}

/// Lys Alana Dignitary: "{T}: Add {G}{G}. Activate only if there is an Elf
/// card in your graveyard."
#[test]
fn lys_alana_dignitary_taps_for_two_only_with_an_elf_card_in_your_graveyard() {
    let without = Scenario::new()
        .battlefield(P0, &[LYS_ALANA_DIGNITARY])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let dignitary = without
        .find_on_battlefield(P0, &LYS_ALANA_DIGNITARY)
        .unwrap();
    let index = without
        .abilities_of(dignitary)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    assert!(activate(&without, P0, dignitary, index, vec![], Payment::default()).is_err());

    let with = Scenario::new()
        .battlefield(P0, &[LYS_ALANA_DIGNITARY])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .build();
    let dignitary = with.find_on_battlefield(P0, &LYS_ALANA_DIGNITARY).unwrap();
    let s = activate(&with, P0, dignitary, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Lys Alana Informant: "When this creature enters or dies, surveil 1."
#[test]
fn lys_alana_informant_surveils_as_it_enters_and_dies() {
    let s = Scenario::new()
        .hand(P0, &[LYS_ALANA_INFORMANT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_and_settle(&s, &LYS_ALANA_INFORMANT, vec![]));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let informant = s.find_on_battlefield(P0, &LYS_ALANA_INFORMANT).unwrap();
    let s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(informant)]);
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_none());
}

/// Midnight Tilling: "Mill four cards, then you may return a permanent card
/// from among them to your hand."
#[test]
fn midnight_tilling_mills_four_and_may_return_a_permanent_card() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[MIDNIGHT_TILLING])
        .library(
            P0,
            &[LIGHTNING_BOLT, BEAR_CUB, FOREST, GIANT_GROWTH, ISLAND],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &MIDNIGHT_TILLING, vec![]);
    assert_eq!(s.player(P0).library.len(), 1);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let mut c = candidates.clone();
            c.sort();
            let mut want = vec![cub, forest];
            want.sort();
            assert_eq!(c, want, "permanent cards milled this way only");
        }
        other => panic!("expected a choice, got {other:?}"),
    }
    let kept = choose(&s, P0, vec![cub]);
    assert!(kept.find_in_hand(P0, &BEAR_CUB).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
}

/// Mistmeadow Council: "This spell costs {1} less to cast if you control a
/// Kithkin."; "When this creature enters, draw a card."
#[test]
fn mistmeadow_council_costs_one_less_with_a_kithkin_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[MISTMEADOW_COUNCIL])
        .library(P0, &[ISLAND])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &MISTMEADOW_COUNCIL,
            vec![],
            Payment::tap(&forests[..4])
        )
        .is_err()
    );
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MISTMEADOW_COUNCIL,
        vec![],
        Payment::tap(&forests),
    )));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());

    let kithkin = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, CROSSROADS_WATCHER])
        .hand(P0, &[MISTMEADOW_COUNCIL])
        .library(P0, &[ISLAND])
        .build();
    let forests = kithkin.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &kithkin,
        P0,
        &MISTMEADOW_COUNCIL,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s.find_on_battlefield(P0, &MISTMEADOW_COUNCIL).is_some());
}

/// Moon-Vigil Adherents: "Trample"; "This creature gets +1/+1 for each
/// creature you control and each creature card in your graveyard."
#[test]
fn moon_vigil_adherents_counts_creatures_and_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[MOON_VIGIL_ADHERENTS, BEAR_CUB, FOREST])
        .graveyard(P0, &[LLANOWAR_ELVES, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let adherents = s.find_on_battlefield(P0, &MOON_VIGIL_ADHERENTS).unwrap();
    assert_eq!(
        (s.power(adherents), s.toughness(adherents)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(adherents, Keyword::Trample));
}

/// Morcant's Eyes: "At the beginning of your upkeep, surveil 1."
#[test]
fn morcants_eyes_surveils_in_your_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Untap)
        .battlefield(P0, &[MORCANTS_EYES])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Morcant's Eyes: "{4}{G}{G}, Sacrifice this enchantment: Create X 2/2
/// black and green Elf creature tokens, where X is the number of Elf cards
/// in your graveyard. Activate only as a sorcery."
#[test]
fn morcants_eyes_makes_an_elf_for_each_elf_card_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MORCANTS_EYES])
        .graveyard(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let eyes = s.find_on_battlefield(P0, &MORCANTS_EYES).unwrap();
    let index = ability_index(&s, eyes, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, eyes, index, vec![], Payment::from_pool()).unwrap());
    let elves: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(elves.len(), 2, "the Llanowar Elves and the Eyes themselves");
    let c = s.characteristics(elves[0]).unwrap();
    assert!(c.has_subtype("Elf"));
    assert_eq!(
        (s.power(elves[0]), s.toughness(elves[0])),
        (Some(2), Some(2))
    );
}

#[test]
fn morcants_eyes_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MORCANTS_EYES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let eyes = s.find_on_battlefield(P0, &MORCANTS_EYES).unwrap();
    let index = ability_index(&s, eyes, "Sacrifice this enchantment");
    assert!(activate(&s, P0, eyes, index, vec![], Payment::from_pool()).is_err());
}

/// The tokens `player` controls.
fn tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// Mutable Explorer: "Changeling. When this creature enters, create a
/// tapped Mutavault token."
#[test]
fn mutable_explorer_makes_a_tapped_mutavault() {
    let s = Scenario::new()
        .hand(P0, &[MUTABLE_EXPLORER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_and_settle(&s, &MUTABLE_EXPLORER, vec![]));
    let explorer = s.find_on_battlefield(P0, &MUTABLE_EXPLORER).unwrap();
    assert!(s.characteristics(explorer).unwrap().has_subtype("Elf"));
    let tokens = tokens(&s, P0);
    assert_eq!(tokens.len(), 1);
    let vault = s.object(tokens[0]).unwrap();
    assert_eq!(vault.card.name, "Mutavault");
    assert!(vault.tapped);
    assert!(s.characteristics(tokens[0]).unwrap().is_land());
}

/// Pitiless Fists: the enchanted creature (+2/+2) fights up to one creature
/// an opponent controls as the Aura enters.
#[test]
fn pitiless_fists_fights_and_pumps() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[PITILESS_FISTS])
            .mana(P0, ManaType::Green, 4)
            .battlefield(P1, &[BEAR_CUB])
            .build()
    };
    let enchant = |s: &GameState, fight: Target| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = cast_and_settle(s, &PITILESS_FISTS, vec![Target::Object(bear)]);
        resolve_top(&trigger_targets(&s, vec![fight]))
    };
    let s = position();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = enchant(&s, Target::Object(theirs));
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "4 damage");
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(4), Some(4)));
    assert_eq!(s.object(mine).unwrap().damage, 2);
    let s = enchant(&position(), Target::Unchosen);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

/// Prismabasher: "up to X target creatures you control get +X/+X", X the
/// number of colors among your permanents.
#[test]
fn prismabasher_pumps_up_to_x_creatures_by_x() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[PRISMABASHER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = cast_and_settle(&s, &PRISMABASHER, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![
                    Target::Object(lions),
                    Target::Object(bear),
                    Target::Object(elves)
                ],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "white and green: at most two targets"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(lions), Target::Object(bear)],
    ));
    assert_eq!(s.power(lions), Some(4));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(elves), Some(1));
    let basher = s.find_on_battlefield(P0, &PRISMABASHER).unwrap();
    assert!(s.has_keyword(basher, Keyword::Trample));
}

/// Prismatic Undercurrents: searches for up to X basic lands (X colors
/// among your permanents) into your hand; you may play an additional land.
#[test]
fn prismatic_undercurrents_finds_x_basics_and_allows_an_extra_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[PRISMATIC_UNDERCURRENTS])
        .library(P0, &[PLAINS, FOREST, MOUNTAIN, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_and_settle(&s, &PRISMATIC_UNDERCURRENTS, vec![]));
    let library = s.player(P0).library.clone();
    let pick = |name: &str| {
        library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let (plains, forest, mountain) = (pick("Plains"), pick("Forest"), pick("Mountain"));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![plains, forest, mountain],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "white and green: up to two"
    );
    let s = choose(&s, P0, vec![plains, forest]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none());

    // Two lands this turn, not three.
    let s = Scenario::new()
        .battlefield(P0, &[PRISMATIC_UNDERCURRENTS])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = play_land(&play_land(&s, P0, &FOREST), P0, &FOREST);
    let third = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, third).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Pummeler for Hire: gains life equal to the greatest power among your
/// Giants; reach, vigilance and ward {2}.
#[test]
fn pummeler_for_hire_gains_the_greatest_giant_power() {
    let enter = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, others)
            .hand(P0, &[PUMMELER_FOR_HIRE])
            .mana(P0, ManaType::Green, 5)
            .build();
        resolve_top(&cast_and_settle(&s, &PUMMELER_FOR_HIRE, vec![]))
    };
    let s = enter(&[WILDVINE_PUMMELER, SERRA_ANGEL]);
    assert_eq!(s.player(P0).life, 26, "the Wildvine Pummeler's 6");
    let s = enter(&[SERRA_ANGEL]);
    assert_eq!(s.player(P0).life, 24, "its own 4");
    let pummeler = s.find_on_battlefield(P0, &PUMMELER_FOR_HIRE).unwrap();
    assert!(s.has_keyword(pummeler, Keyword::Reach));
    assert!(s.has_keyword(pummeler, Keyword::Vigilance));
}

/// Pummeler for Hire's ward {2}: an opponent's spell targeting it is
/// countered unless they pay {2}.
#[test]
fn pummeler_for_hire_has_ward_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PUMMELER_FOR_HIRE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let pummeler = s.find_on_battlefield(P0, &PUMMELER_FOR_HIRE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(pummeler)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the ward trigger above the Bolt");
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "the Bolt was countered");
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Safewright Cavalry: "{5}: Target Elf you control gets +2/+2"; it can't
/// be blocked by more than one creature.
#[test]
fn safewright_cavalry_pumps_an_elf_and_limits_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFEWRIGHT_CAVALRY, LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cavalry = s.find_on_battlefield(P0, &SAFEWRIGHT_CAVALRY).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, cavalry, "Target Elf");
    assert!(
        activate(
            &s,
            P0,
            cavalry,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cavalry,
            index,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(3), Some(3)));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAFEWRIGHT_CAVALRY])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let cavalry = s.find_on_battlefield(P0, &SAFEWRIGHT_CAVALRY).unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = advance_until(&attack(&s, P0, &[cavalry], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blockers: &[ObjectId]| {
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: cavalry,
                })
                .collect(),
        )
        .build()
    };
    assert!(apply(&s, blocks(&bears), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, blocks(&bears[..1]), &ApplyFlags::NONE).is_ok());
}

/// Sapling Nursery: affinity for Forests, a Treefolk on landfall, and
/// "{1}{G}, Exile this enchantment: Treefolk and Forests you control gain
/// indestructible until end of turn."
#[test]
fn sapling_nursery_costs_less_per_forest_and_makes_treefolk() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[SAPLING_NURSERY, FOREST])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // {6}{G}{G} less {4}: the four Forests pay for it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAPLING_NURSERY,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s.find_on_battlefield(P0, &SAPLING_NURSERY).is_some());
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let tokens = tokens(&s, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        (s.power(tokens[0]), s.toughness(tokens[0])),
        (Some(3), Some(4))
    );
    assert!(s.has_keyword(tokens[0], Keyword::Reach));
}

#[test]
fn sapling_nursery_exiles_itself_to_protect_treefolk_and_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[SAPLING_NURSERY, FOREST, BEAR_CUB])
        .permanent(
            P0,
            mtg_engine::cards::token(&mtg_engine::cards::token_ids::TREEFOLK_3_4_GREEN).unwrap(),
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let nursery = s.find_on_battlefield(P0, &SAPLING_NURSERY).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let treefolk = tokens(&s, P0)[0];
    let index = ability_index(&s, nursery, "Exile this enchantment");
    let s = resolve_top(&activate(&s, P0, nursery, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SAPLING_NURSERY).is_none());
    assert!(s.has_keyword(forest, Keyword::Indestructible));
    assert!(s.has_keyword(treefolk, Keyword::Indestructible));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

/// Selfless Safewright: "choose a creature type. Other permanents you
/// control of that type gain hexproof and indestructible until end of turn."
#[test]
fn selfless_safewright_protects_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[SELFLESS_SAFEWRIGHT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast_and_settle(&s, &SELFLESS_SAFEWRIGHT, vec![]));
    let s = name(&s, P0, "Elf");
    let safewright = s.find_on_battlefield(P0, &SELFLESS_SAFEWRIGHT).unwrap();
    for keyword in [Keyword::Hexproof, Keyword::Indestructible] {
        assert!(s.has_keyword(elves, keyword));
        assert!(!s.has_keyword(bear, keyword));
        assert!(!s.has_keyword(theirs, keyword));
        assert!(!s.has_keyword(safewright, keyword), "other permanents");
    }
}

/// Shimmerwilds Growth: the enchanted land is the chosen color and adds an
/// additional mana of that color when tapped for mana.
#[test]
fn shimmerwilds_growth_colors_the_land_and_adds_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[SHIMMERWILDS_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast_and_settle(&s, &SHIMMERWILDS_GROWTH, vec![Target::Object(forest)]);
    let s = option(&s, P0, 1); // Blue, in `Color::ALL` order
    assert_eq!(s.characteristics(forest).unwrap().colors, vec![Color::Blue]);
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.get(ManaType::Green), 1);
    assert_eq!(pool.get(ManaType::Blue), 1);
}

/// Spry and Mighty: X is the difference between the two chosen creatures'
/// powers; draw X and they get +X/+X and trample.
#[test]
fn spry_and_mighty_draws_and_pumps_by_the_power_difference() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[SPRY_AND_MIGHTY])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Green, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = cast_and_settle(&s, &SPRY_AND_MIGHTY, vec![]);
    let s = choose(&s, P0, vec![elves, angel]);
    assert_eq!(s.player(P0).hand.len(), 3, "X = 4 - 1");
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(7), Some(7)));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(4), Some(4)));
    assert_eq!(s.power(bear), Some(2));
    assert!(s.has_keyword(angel, Keyword::Trample));
    assert!(s.has_keyword(elves, Keyword::Trample));
    assert!(!s.has_keyword(bear, Keyword::Trample));
}

/// Surly Farrier: "{T}: Target creature you control gets +1/+1 and gains
/// vigilance until end of turn. Activate only as a sorcery."
#[test]
fn surly_farrier_pumps_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SURLY_FARRIER, BEAR_CUB])
        .build();
    let farrier = s.find_on_battlefield(P0, &SURLY_FARRIER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            farrier,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s2.power(bear), s2.toughness(bear)), (Some(3), Some(3)));
    assert!(s2.has_keyword(bear, Keyword::Vigilance));
    let s = cast(
        &Scenario::new()
            .battlefield(P0, &[SURLY_FARRIER, BEAR_CUB])
            .hand(P0, &[GIANT_GROWTH])
            .mana(P0, ManaType::Green, 1)
            .build(),
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let farrier = s.find_on_battlefield(P0, &SURLY_FARRIER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            farrier,
            0,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err(),
        "not with a spell on the stack"
    );
}

/// Tend the Sprigs: a basic land onto the battlefield tapped, then a
/// Treefolk if you control seven or more lands and/or Treefolk.
#[test]
fn tend_the_sprigs_fetches_a_land_and_makes_a_treefolk_at_seven() {
    let tend = |lands: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![FOREST; lands])
            .hand(P0, &[TEND_THE_SPRIGS])
            .library(P0, &[BEAR_CUB, FOREST])
            .mana(P0, ManaType::Green, 3)
            .build();
        let s = cast_and_settle(&s, &TEND_THE_SPRIGS, vec![]);
        let forest = s.player(P0).library[1];
        let s = choose(&s, P0, vec![forest]);
        let entered = s
            .find_all_on_battlefield(P0, &FOREST)
            .into_iter()
            .filter(|f| s.object(*f).unwrap().tapped)
            .count();
        assert_eq!(entered, 1, "the found Forest enters tapped");
        assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), lands + 1);
        tokens(&s, P0).len()
    };
    assert_eq!(tend(6), 1, "seven lands");
    assert_eq!(tend(5), 0, "six lands");
}

/// Thoughtweft Charge: +3/+3, and a card if a creature entered under your
/// control this turn.
#[test]
fn thoughtweft_charge_draws_only_after_a_creature_entered() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[THOUGHTWEFT_CHARGE, LLANOWAR_ELVES])
            .library(P0, &[FOREST; 3])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let charge = |s: &GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = cast_and_settle(s, &THOUGHTWEFT_CHARGE, vec![Target::Object(bear)]);
        assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
        s
    };
    let s = charge(&position());
    assert_eq!(s.player(P0).hand.len(), 1, "no draw: just the Elves");
    let s = cast_and_settle(&position(), &LLANOWAR_ELVES, vec![]);
    let s = charge(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew one");
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Thoughtweft Charge: a creature "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn thoughtweft_charge_counts_a_creature_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[THOUGHTWEFT_CHARGE, LLANOWAR_ELVES, HARMLESS_OFFERING])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_settle(&s, &LLANOWAR_ELVES, vec![]);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = give_away(&s, P0, elves);
    let s = cast_and_settle(&s, &THOUGHTWEFT_CHARGE, vec![Target::Object(bear)]);
    assert_eq!(s.player(P0).library.len(), 2, "drew one");
}

/// Unforgiving Aim: destroy a creature with flying, destroy an enchantment,
/// or create a 2/2 Elf.
#[test]
fn unforgiving_aim_has_three_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, PRISMATIC_UNDERCURRENTS])
        .hand(P0, &[UNFORGIVING_AIM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let enchantment = s.find_on_battlefield(P1, &PRISMATIC_UNDERCURRENTS).unwrap();
    let aim = |mode: usize, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &UNFORGIVING_AIM).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
        .map(|s| resolve_top(&s))
    };
    assert!(aim(0, vec![Target::Object(bear)]).is_err(), "no flying");
    let s1 = aim(0, vec![Target::Object(angel)]).unwrap();
    assert!(s1.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(aim(1, vec![Target::Object(angel)]).is_err());
    let s2 = aim(1, vec![Target::Object(enchantment)]).unwrap();
    assert!(s2.find_in_graveyard(P1, &PRISMATIC_UNDERCURRENTS).is_some());
    let s3 = aim(2, vec![]).unwrap();
    let tokens = tokens(&s3, P0);
    assert_eq!(tokens.len(), 1);
    assert!(s3.characteristics(tokens[0]).unwrap().has_subtype("Elf"));
}

/// Vinebred Brawler: must be blocked if able; whenever it attacks, another
/// target Elf you control gets +2/+1.
#[test]
fn vinebred_brawler_pumps_another_elf_and_must_be_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VINEBRED_BRAWLER, LLANOWAR_ELVES])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let brawler = s.find_on_battlefield(P0, &VINEBRED_BRAWLER).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[brawler], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(brawler)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another Elf"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(3), Some(2)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Cub must block it"
    );
    // Blocking it is legal (`block` panics otherwise).
    block(&s, P1, bear, brawler);
}

/// Virulent Emissary: "Whenever another creature you control enters, you
/// gain 1 life."
#[test]
fn virulent_emissary_gains_life_as_another_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[VIRULENT_EMISSARY, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &VIRULENT_EMISSARY, vec![]);
    assert!(s.stack.is_empty(), "not for itself");
    let emissary = s.find_on_battlefield(P0, &VIRULENT_EMISSARY).unwrap();
    assert!(s.has_keyword(emissary, Keyword::Deathtouch));
    let s = resolve_top(&cast_and_settle(&s, &LLANOWAR_ELVES, vec![]));
    assert_eq!(s.player(P0).life, 21);
}

/// Wildvine Pummeler: "costs {1} less to cast for each color among
/// permanents you control".
#[test]
fn wildvine_pummeler_costs_one_less_per_color() {
    let position = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
            .hand(P0, &[WILDVINE_PUMMELER])
            .mana(P0, ManaType::Green, mana)
            .build()
    };
    assert!(
        try_cast(
            &position(4),
            P0,
            &WILDVINE_PUMMELER,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_and_settle(&position(5), &WILDVINE_PUMMELER, vec![]);
    let pummeler = s.find_on_battlefield(P0, &WILDVINE_PUMMELER).unwrap();
    assert!(s.has_keyword(pummeler, Keyword::Reach));
    assert!(s.has_keyword(pummeler, Keyword::Trample));
}

/// Safewright Cavalry: "Target Elf you control" is any Elf permanent, a
/// noncreature changeling artifact too; the bonus applies once it is a
/// creature (611.2c).
#[test]
fn safewright_cavalry_pumps_a_noncreature_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFEWRIGHT_CAVALRY, FIRDOCH_CORE])
        .mana(P0, ManaType::Green, 9)
        .build();
    let cavalry = s.find_on_battlefield(P0, &SAFEWRIGHT_CAVALRY).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let index = ability_index(&s, cavalry, "Target Elf");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cavalry,
            index,
            vec![Target::Object(core)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let animate = ability_index(&s, core, "4/4 artifact creature");
    let s = resolve_top(&activate(&s, P0, core, animate, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(core), s.toughness(core)), (Some(6), Some(6)));
}

/// Spry and Mighty: with fewer than two creatures you control the spell
/// does nothing.
#[test]
fn spry_and_mighty_does_nothing_with_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SPRY_AND_MIGHTY])
        .library(P0, &[FOREST; 5])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_settle(&s, &SPRY_AND_MIGHTY, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Trample));
}
