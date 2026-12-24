//! Behaviour tests for the multicolored Phyrexia: All Will Be One (ONE)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Melira, the Living Cure: a double striker with toxic 1 attacks Melira's
/// controller: one poison counter in the first damage step, then none, as
/// they can't get additional ones this turn.
#[test]
fn melira_lets_you_get_only_one_poison_counter_a_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MELIRA_THE_LIVING_CURE])
        .battlefield(P1, &[JAWBONE_DUELIST])
        .build();
    let duelist = s.find_on_battlefield(P1, &JAWBONE_DUELIST).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[duelist], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 18, "the damage is still dealt");
    assert_eq!(s.player(P0).poison(), 1);
}

/// Melira: "Exile Melira: Choose another target creature or artifact. When
/// it's put into a graveyard this turn, return that card to the battlefield
/// under its owner's control."
#[test]
fn melira_returns_the_chosen_creature_when_it_dies_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MELIRA_THE_LIVING_CURE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let melira = s.find_on_battlefield(P0, &MELIRA_THE_LIVING_CURE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            melira,
            1,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    exiled(&s, &MELIRA_THE_LIVING_CURE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P1, &BEAR_CUB);
    assert!(back.is_some(), "returned under its owner's control");
    assert_ne!(back, Some(cub), "a new object");
}

/// Ezuri, Stalker of Spheres: "When Ezuri enters, you may pay {3}. If you
/// do, proliferate twice. Whenever you proliferate, draw a card."
#[test]
fn ezuri_pays_to_proliferate_twice_and_draws_for_each() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[EZURI_STALKER_OF_SPHERES])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EZURI_STALKER_OF_SPHERES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(s.stack.len(), 2, "a draw trigger for each proliferate");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2);

    // Declining the payment: no proliferate, no draw.
    let s = Scenario::new()
        .hand(P0, &[EZURI_STALKER_OF_SPHERES])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EZURI_STALKER_OF_SPHERES,
        vec![],
        Payment::from_pool(),
    ));
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.stack.is_empty());
    assert!(s.player(P0).hand.is_empty());
}

/// Voidwing Hybrid: "Flying. Toxic 1. When you proliferate, return this
/// card from your graveyard to your hand." Only from the graveyard: on the
/// battlefield it doesn't trigger.
#[test]
fn voidwing_hybrid_returns_to_hand_when_you_proliferate() {
    let s = Scenario::new()
        .graveyard(P0, &[VOIDWING_HYBRID])
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &VOIDWING_HYBRID).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[VOIDWING_HYBRID])
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let hybrid = s.find_on_battlefield(P0, &VOIDWING_HYBRID).unwrap();
    assert!(s.has_keyword(hybrid, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

fn loyalty_of(s: &GameState, card: &OracleId) -> u32 {
    let id = s.find_on_battlefield(P0, card).unwrap();
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Nahiri, the Unforgiving: "Compleated ({R/W/P} can be paid with {R},
/// {W}, or 2 life. If life was paid, this planeswalker enters with two
/// fewer loyalty counters.)"
#[test]
fn nahiri_the_unforgiving_pays_its_hybrid_phyrexian_symbol_with_red_white_or_life() {
    let cast_nahiri = |mana: &[(ManaType, u32)], life: u32| {
        let mut scenario = Scenario::new().hand(P0, &[NAHIRI_THE_UNFORGIVING]);
        for (kind, n) in mana {
            scenario = scenario.mana(P0, *kind, *n);
        }
        let paid = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        try_cast(&scenario.build(), P0, &NAHIRI_THE_UNFORGIVING, vec![], paid)
            .map(|s| resolve_top(&s))
    };
    let red = cast_nahiri(&[(ManaType::Red, 3), (ManaType::White, 1)], 0).unwrap();
    assert_eq!(loyalty_of(&red, &NAHIRI_THE_UNFORGIVING), 5);
    let white = cast_nahiri(&[(ManaType::Red, 1), (ManaType::White, 3)], 0).unwrap();
    assert_eq!(loyalty_of(&white, &NAHIRI_THE_UNFORGIVING), 5);
    let life = cast_nahiri(&[(ManaType::Red, 2), (ManaType::White, 1)], 1).unwrap();
    assert_eq!(life.player(P0).life, 18);
    assert_eq!(loyalty_of(&life, &NAHIRI_THE_UNFORGIVING), 3);
    // Green pays only its generic mana.
    assert!(
        cast_nahiri(
            &[
                (ManaType::Red, 1),
                (ManaType::White, 1),
                (ManaType::Green, 2)
            ],
            0
        )
        .is_err()
    );
}

/// Nahiri, the Unforgiving: "0: Exile target creature or Equipment card
/// with mana value less than Nahiri's loyalty from your graveyard. Create a
/// token that's a copy of it. That token gains haste. Exile it at the
/// beginning of the next end step."
#[test]
fn nahiri_the_unforgiving_copies_a_card_from_your_graveyard_until_the_end_step() {
    let big = CardDefinition::creature(OracleId::new("test-big"), "Big One", "{4}{G}", &[], 5, 5);
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_UNFORGIVING])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_graveyard(P0, big)
        .build();
    let nahiri = s.find_on_battlefield(P0, &NAHIRI_THE_UNFORGIVING).unwrap();
    let zero = ability_index(&s, nahiri, "0: Exile");
    let in_graveyard = |name: &str| {
        s.player(P0)
            .graveyard
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    // Mana value 5 isn't less than 5.
    assert!(
        activate(
            &s,
            P0,
            nahiri,
            zero,
            vec![Target::Object(in_graveyard("Big One"))],
            Payment::default()
        )
        .is_err()
    );
    let bears = in_graveyard("Grizzly Bears");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            nahiri,
            zero,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).graveyard.len(), 1, "the Bears were exiled");
    let token = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("a token copy");
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert!(
        s.object(token).is_none_or(|o| !o.is_on_battlefield()),
        "exiled at the end step"
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Nahiri, the Unforgiving: "+1: Until your next turn, up to one target
/// creature attacks a player each combat if able."
#[test]
fn nahiri_the_unforgiving_makes_a_creature_attack_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_THE_UNFORGIVING, GRIZZLY_BEARS])
        .build();
    let nahiri = s.find_on_battlefield(P0, &NAHIRI_THE_UNFORGIVING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plus = ability_index(&s, nahiri, "attacks a player");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            nahiri,
            plus,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "rule 508.1d: it must attack"
    );
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.object(bears).unwrap().is_attacking());
}

/// Lukka, Bound to Ruin: "Compleated ({R/G/P} can be paid with {R}, {G},
/// or 2 life. If life was paid, this planeswalker enters with two fewer
/// loyalty counters.)"
#[test]
fn lukka_bound_to_ruin_pays_its_hybrid_phyrexian_symbol_with_red_green_or_life() {
    let cast_lukka = |red: u32, green: u32, life: u32| {
        let s = Scenario::new()
            .hand(P0, &[LUKKA_BOUND_TO_RUIN])
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Green, green)
            .build();
        let paid = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        resolve_top(&try_cast(&s, P0, &LUKKA_BOUND_TO_RUIN, vec![], paid).unwrap())
    };
    assert_eq!(loyalty_of(&cast_lukka(4, 1, 0), &LUKKA_BOUND_TO_RUIN), 5);
    assert_eq!(loyalty_of(&cast_lukka(1, 4, 0), &LUKKA_BOUND_TO_RUIN), 5);
    let life = cast_lukka(3, 1, 1);
    assert_eq!(life.player(P0).life, 18);
    assert_eq!(loyalty_of(&life, &LUKKA_BOUND_TO_RUIN), 3);
}

/// Lukka, Bound to Ruin: "+1: Add {R}{G}. Spend this mana only to cast
/// creature spells or activate abilities of creatures." and "−1: Create a
/// 3/3 green Phyrexian Beast creature token with toxic 1."
#[test]
fn lukka_bound_to_ruin_adds_creature_mana_and_makes_a_toxic_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[LUKKA_BOUND_TO_RUIN])
        .build();
    let lukka = s.find_on_battlefield(P0, &LUKKA_BOUND_TO_RUIN).unwrap();
    let plus = ability_index(&s, lukka, "+1:");
    let mana = resolve_top(&activate(&s, P0, lukka, plus, vec![], Payment::default()).unwrap());
    let pool = &mana.player(P0).mana_pool;
    assert_eq!((pool.get(ManaType::Red), pool.get(ManaType::Green)), (1, 1));
    assert!(pool.units.iter().all(|u| u.restriction.is_some()));
    let minus = ability_index(&s, lukka, "−1:");
    let s = resolve_top(&activate(&s, P0, lukka, minus, vec![], Payment::default()).unwrap());
    let beast = s
        .find_on_battlefield_named(P0, "Phyrexian Beast Token")
        .expect("a Beast");
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(3), Some(3)));
    assert_eq!(
        s.characteristics(beast).unwrap().abilities,
        vec![Ability::toxic(1)]
    );
}

/// Lukka, Bound to Ruin: "−4: Lukka deals X damage divided as you choose
/// among any number of target creatures and/or planeswalkers, where X is
/// the greatest power among creatures you control as you activate this
/// ability."
#[test]
fn lukka_bound_to_ruin_divides_the_greatest_power_among_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[LUKKA_BOUND_TO_RUIN, HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, GARRUK_WILDSPEAKER])
        .build();
    let lukka = s.find_on_battlefield(P0, &LUKKA_BOUND_TO_RUIN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let garruk = s.find_on_battlefield(P1, &GARRUK_WILDSPEAKER).unwrap();
    let minus = ability_index(&s, lukka, "−4:");
    let with = |targets: Vec<ObjectId>| {
        activate(
            &s,
            P0,
            lukka,
            minus,
            targets.into_iter().map(Target::Object).collect(),
            Payment::default(),
        )
    };
    // X is 3, Hill Giant's power.
    assert!(with(vec![bears, garruk]).is_err(), "two of three");
    let s = resolve_top(&with(vec![bears, bears, garruk]).unwrap());
    assert!(s.object(bears).is_none_or(|o| !o.is_on_battlefield()));
    assert_eq!(s.object(garruk).unwrap().counter(&CounterKind::Loyalty), 2);
}

fn oil_counter() -> CounterKind {
    CounterKind::Named("oil".into())
}

fn oil_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&oil_counter())
}

fn total_toxic(s: &GameState, id: ObjectId) -> i32 {
    s.evaluate_amount(
        &Amount::Quantity {
            of: Objects::This,
            what: Quantity::TotalToxicValue,
        },
        P0,
        Some(id),
    )
}

/// Answers a pending proliferate choosing `targets`; with none to choose
/// the engine may not ask at all.
fn proliferate_choosing(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

/// Casts a card from hand with the pool and resolves the spell.
fn cast_and_resolve(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

/// To P0's attack with `attackers` against P1, until something is on the
/// stack (a combat damage trigger) or combat is over.
fn attack_until_trigger(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, attackers, P1);
    let mut s = advance_until(&s, |s| {
        !s.stack.is_empty() || s.pending.is_some() || s.turn.step == Step::PostcombatMain
    });
    if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        s = advance_until(&s, |s| {
            !s.stack.is_empty() || s.pending.is_some() || s.turn.step == Step::PostcombatMain
        });
    }
    s
}

/// Atraxa, Grand Unifier: flying, vigilance, deathtouch, lifelink; "When
/// Atraxa enters, reveal the top ten cards of your library. For each card
/// type, you may put a card of that type from among the revealed cards into
/// your hand."
#[test]
fn atraxa_puts_one_card_of_each_type_into_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[ATRAXA_GRAND_UNIFIER])
        .library(
            P0,
            &[
                FOREST,
                FOREST,
                BEAR_CUB,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                GOLIATH_HATCHERY,
                CRUCIBLE_OF_WORLDS,
                CARNIVOROUS_CANOPY,
                NISSA_ASCENDED_ANIMIST,
                ISLAND,
                HILL_GIANT,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_and_resolve(&s, &ATRAXA_GRAND_UNIFIER));
    let atraxa = s.find_on_battlefield(P0, &ATRAXA_GRAND_UNIFIER).unwrap();
    for keyword in [
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Deathtouch,
        Keyword::Lifelink,
    ] {
        assert!(s.has_keyword(atraxa, keyword));
    }
    let pick = |names: &[OracleId]| -> Vec<ObjectId> {
        names
            .iter()
            .map(|n| find_in_library(&s, P0, n).unwrap())
            .collect()
    };
    // Two creature cards: at most one card of each type.
    let both_creatures = pick(&[BEAR_CUB, GRIZZLY_BEARS]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: both_creatures,
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let chosen = pick(&[
        FOREST,
        BEAR_CUB,
        LIGHTNING_BOLT,
        GOLIATH_HATCHERY,
        CRUCIBLE_OF_WORLDS,
        CARNIVOROUS_CANOPY,
        NISSA_ASCENDED_ANIMIST,
    ]);
    let s = choose(&s, P0, chosen);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.find_in_hand(P0, &NISSA_ASCENDED_ANIMIST).is_some());
    // The cards not taken (the second Forest, the Island, the other
    // creatures) went to the bottom; the eleventh card was never revealed.
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Atraxa, Grand Unifier: kindred is a card type too (rule 205.2a; the
/// reminder text's list leaves it out), so a Kindred Instant can be the
/// kindred card beside another instant.
#[test]
fn atraxa_takes_a_kindred_card_as_its_own_type() {
    let s = Scenario::new()
        .hand(P0, &[ATRAXA_GRAND_UNIFIER])
        .library(P0, &[TARFIRE, LIGHTNING_BOLT, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_and_resolve(&s, &ATRAXA_GRAND_UNIFIER));
    let pick = |names: &[OracleId]| -> Vec<ObjectId> {
        names
            .iter()
            .map(|n| find_in_library(&s, P0, n).unwrap())
            .collect()
    };
    // Two plain instants: still one card of each type.
    let two_instants = GameAction::ChooseObjects {
        player: P0,
        objects: pick(&[LIGHTNING_BOLT, SHOCK]),
    };
    assert!(apply(&s, two_instants, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, pick(&[TARFIRE, LIGHTNING_BOLT, FOREST]));
    assert!(s.find_in_hand(P0, &TARFIRE).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Cephalopod Sentry: flying; "Cephalopod Sentry's power is equal to the
/// number of artifacts you control."
#[test]
fn cephalopod_sentry_counts_your_artifacts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CEPHALOPOD_SENTRY, CRUCIBLE_OF_WORLDS, GOLDWARDENS_HELM],
        )
        .battlefield(P1, &[CRUCIBLE_OF_WORLDS])
        .build();
    let sentry = s.find_on_battlefield(P0, &CEPHALOPOD_SENTRY).unwrap();
    assert!(s.has_keyword(sentry, Keyword::Flying));
    assert_eq!(
        (s.power(sentry), s.toughness(sentry)),
        (Some(3), Some(5)),
        "itself and your two artifacts"
    );
}

/// Charforger: "When this creature enters, create a 1/1 red Phyrexian Goblin
/// creature token." and "Whenever another creature or artifact you control
/// is put into a graveyard from the battlefield, put an oil counter on this
/// creature."
#[test]
fn charforger_makes_a_goblin_and_counts_your_permanents_going_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, CRUCIBLE_OF_WORLDS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[CHARFORGER, LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 9)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_and_resolve(&s, &CHARFORGER));
    let charforger = s.find_on_battlefield(P0, &CHARFORGER).unwrap();
    let goblin = s
        .find_on_battlefield_named(P0, "Phyrexian Goblin Token")
        .expect("a Goblin token");
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(1), Some(1)));
    assert_eq!(oil_on(&s, charforger), 0);
    let bolt = |s: &GameState, target: ObjectId| {
        let s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    // The opponent's creature isn't yours.
    let s = bolt(&s, theirs);
    assert_eq!(oil_on(&s, charforger), 0);
    // Your own creature (and a token) is.
    let s = bolt(&s, cub);
    assert_eq!(oil_on(&s, charforger), 1);
    let s = bolt(&s, goblin);
    assert_eq!(
        oil_on(&s, charforger),
        2,
        "a token goes to the graveyard too"
    );
}

/// Charforger: "Remove three oil counters from this creature: Exile the top
/// card of your library. You may play that card this turn."
#[test]
fn charforger_spends_oil_counters_to_play_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARFORGER])
        .counters(P0, &CHARFORGER, oil_counter(), 4)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let charforger = s.find_on_battlefield(P0, &CHARFORGER).unwrap();
    let i = ability_index(&s, charforger, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, charforger, i, vec![], Payment::default()).unwrap());
    assert_eq!(oil_on(&s, charforger), 1);
    let forest = exiled(&s, &FOREST);
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    // Not enough counters.
    assert!(activate(&s, P0, charforger, i, vec![], Payment::default()).is_err());
}

/// Cinderslash Ravager: "This spell costs {1} less to cast for each
/// permanent you control with oil counters on it." Vigilance. "When this
/// creature enters, it deals 1 damage to each creature your opponents
/// control."
#[test]
fn cinderslash_ravager_is_cheaper_and_pings_the_opponents_creatures() {
    let setup = |oil_permanents: usize, mana: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[AXIOM_ENGRAVER, FONT_OF_PROGRESS, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .hand(P0, &[CINDERSLASH_RAVAGER])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1 + mana)
            .counters(P0, &AXIOM_ENGRAVER, oil_counter(), 1)
            .counters(P0, &FONT_OF_PROGRESS, oil_counter(), 1)
            .build();
        if oil_permanents < 2 {
            let id = s.find_on_battlefield(P0, &FONT_OF_PROGRESS).unwrap();
            s.objects.get_mut(&id).unwrap().counters.clear();
        }
        s
    };
    // Two oil permanents: {4}{R}{G} - 2 = {2}{R}{G}.
    let s = setup(2, 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CINDERSLASH_RAVAGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let ravager = s.find_on_battlefield(P0, &CINDERSLASH_RAVAGER).unwrap();
    assert!(s.has_keyword(ravager, Keyword::Vigilance));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert!(
        s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "2/1 dies"
    );
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(cub).unwrap().damage, 0, "your creatures are safe");
    // One oil permanent: {3}{R}{G}: the same four mana aren't enough.
    let one = setup(1, 2);
    assert!(try_cast(&one, P0, &CINDERSLASH_RAVAGER, vec![], Payment::from_pool()).is_err());
}

/// Glissa Sunslayer: first strike, deathtouch; combat damage to a player:
/// choose one — draw a card and lose 1 life; destroy target enchantment; or
/// remove up to three counters from target permanent.
#[test]
fn glissa_sunslayer_draws_destroys_an_enchantment_or_removes_counters() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[GLISSA_SUNSLAYER])
            .battlefield(P1, &[GOLIATH_HATCHERY, ARMORED_SCRAPGORGER])
            .counters(P1, &ARMORED_SCRAPGORGER, oil_counter(), 5)
            .unknown_library(P0, 5)
            .build()
    };
    let s = setup();
    let glissa = s.find_on_battlefield(P0, &GLISSA_SUNSLAYER).unwrap();
    assert!(s.has_keyword(glissa, Keyword::FirstStrike));
    assert!(s.has_keyword(glissa, Keyword::Deathtouch));
    let triggered = attack_until_trigger(&s, &[glissa]);
    assert!(
        matches!(triggered.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        triggered.pending
    );
    // Draw a card and lose 1 life.
    let hand = triggered.player(P0).hand.len();
    let drawn = resolve_top(&option(&triggered, P0, 0));
    assert_eq!(drawn.player(P0).hand.len(), hand + 1);
    assert_eq!(drawn.player(P0).life, 19);
    // Destroy target enchantment.
    let hatchery = triggered
        .find_on_battlefield(P1, &GOLIATH_HATCHERY)
        .unwrap();
    let destroyed = option(&triggered, P0, 1);
    let destroyed = resolve_top(&choose_targets(
        &destroyed,
        P0,
        vec![Target::Object(hatchery)],
    ));
    assert!(
        destroyed
            .find_on_battlefield(P1, &GOLIATH_HATCHERY)
            .is_none()
    );
    // Remove up to three counters from target permanent.
    let scrap = triggered
        .find_on_battlefield(P1, &ARMORED_SCRAPGORGER)
        .unwrap();
    let removing = option(&triggered, P0, 2);
    let removing = resolve_top(&choose_targets(&removing, P0, vec![Target::Object(scrap)]));
    // Up to three: the options remove 0, 1, 2 or 3 oil counters.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = &removing.pending
    else {
        panic!("expected a counter choice, got {:?}", removing.pending);
    };
    assert_eq!(options.len(), 4);
    let three = option(&removing, P0, 3);
    assert_eq!(oil_on(&three, scrap), 2);
    let none = option(&removing, P0, 0);
    assert_eq!(oil_on(&none, scrap), 5, "up to: none is allowed");
}

/// How many Phyrexian Mite tokens `player` controls.
fn mites(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Phyrexian Mite Token")
        .count()
}

/// Jor Kadeen, First Goldwarden: "Whenever Jor Kadeen attacks, it gets +X/+X
/// until end of turn, where X is the number of equipped creatures you
/// control. Then if Jor Kadeen's power is 4 or greater, draw a card."
#[test]
fn jor_kadeen_grows_for_each_equipped_creature_and_draws_at_four_power() {
    let attack_with = |extra_equipped: bool| {
        let mut s = Scenario::new()
            .battlefield(P0, &[JOR_KADEEN_FIRST_GOLDWARDEN, BEAR_CUB])
            .attached(P0, &GOLDWARDENS_HELM, P0, &JOR_KADEEN_FIRST_GOLDWARDEN)
            .unknown_library(P0, 5)
            .build();
        if extra_equipped {
            s = Scenario::new()
                .battlefield(P0, &[JOR_KADEEN_FIRST_GOLDWARDEN, BEAR_CUB])
                .attached(P0, &GOLDWARDENS_HELM, P0, &JOR_KADEEN_FIRST_GOLDWARDEN)
                .attached(P0, &HEXGOLD_HOVERWINGS, P0, &BEAR_CUB)
                .unknown_library(P0, 5)
                .build();
        }
        let jor = s
            .find_on_battlefield(P0, &JOR_KADEEN_FIRST_GOLDWARDEN)
            .unwrap();
        let hand = s.player(P0).hand.len();
        let s = attack_until_trigger(&s, &[jor]);
        let s = resolve_top(&s);
        (s.power(jor).unwrap(), s.player(P0).hand.len() - hand)
    };
    // Equipped Jor (+0/+1) alone: X = 1, power 3: no card.
    assert_eq!(attack_with(false), (3, 0));
    // Hexgold Hoverwings on the Bear Cub too: Jor 3/3 (+1/+0 for being
    // equipped), X = 2: power 5, so a card.
    assert_eq!(attack_with(true), (5, 1));
}

/// Malcator, Purity Overseer: "When Malcator enters, create a 3/3
/// colorless Phyrexian Golem artifact creature token."
#[test]
fn malcator_makes_a_golem_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MALCATOR_PURITY_OVERSEER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast_and_resolve(&s, &MALCATOR_PURITY_OVERSEER));
    let golem = s
        .find_on_battlefield_named(P0, "Phyrexian Golem Token")
        .unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(3), Some(3)));
}

/// Malcator: "At the beginning of your end step, if three or more
/// artifacts entered the battlefield under your control this turn, create a
/// 3/3 ... Golem."
#[test]
fn malcator_makes_another_golem_after_three_artifacts_entered() {
    let run = |artifacts: usize| {
        let mut s = Scenario::new()
            .battlefield(P0, &[MALCATOR_PURITY_OVERSEER])
            .hand(P0, &[INCUBATION_SAC; 3])
            .mana(P0, ManaType::Green, 3)
            .build();
        for _ in 0..artifacts {
            s = cast_and_resolve(&s, &INCUBATION_SAC);
        }
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty() || s.turn.number == 2
        });
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.permanents()
            .filter(|o| o.card.name == "Phyrexian Golem Token")
            .count()
    };
    assert_eq!(run(3), 1);
    assert_eq!(run(2), 0, "only two artifacts entered");
}

/// Migloz, Maze Crusher: "{1}, Remove an oil counter from Migloz: It gains
/// vigilance and menace until end of turn." "{2}, Remove two oil counters
/// from Migloz: It gets +2/+2 until end of turn." "{3}, Remove three oil
/// counters from Migloz: Destroy target artifact or enchantment."
#[test]
fn migloz_spends_oil_counters_for_each_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGLOZ_MAZE_CRUSHER])
        .counters(P0, &MIGLOZ_MAZE_CRUSHER, oil_counter(), 5)
        .battlefield(P1, &[GOLIATH_HATCHERY, BEAR_CUB])
        .mana(P0, ManaType::Red, 6)
        .build();
    let migloz = s.find_on_battlefield(P0, &MIGLOZ_MAZE_CRUSHER).unwrap();
    let hatchery = s.find_on_battlefield(P1, &GOLIATH_HATCHERY).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let evasion = ability_index(&s, migloz, "gains vigilance and menace");
    let grow = ability_index(&s, migloz, "+2/+2");
    let destroy = ability_index(&s, migloz, "Destroy target artifact or enchantment");
    let s = resolve_top(&activate(&s, P0, migloz, evasion, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, migloz), 4);
    assert!(s.has_keyword(migloz, Keyword::Vigilance));
    assert!(s.has_keyword(migloz, Keyword::Menace));
    let s = resolve_top(&activate(&s, P0, migloz, grow, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, migloz), 2);
    assert_eq!((s.power(migloz), s.toughness(migloz)), (Some(6), Some(6)));
    // Two counters left: the three-counter ability can't be paid.
    assert!(
        activate(
            &s,
            P0,
            migloz,
            destroy,
            vec![Target::Object(hatchery)],
            Payment::from_pool()
        )
        .is_err()
    );
    let fresh = Scenario::new()
        .battlefield(P0, &[MIGLOZ_MAZE_CRUSHER])
        .counters(P0, &MIGLOZ_MAZE_CRUSHER, oil_counter(), 5)
        .battlefield(P1, &[GOLIATH_HATCHERY, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let migloz = fresh.find_on_battlefield(P0, &MIGLOZ_MAZE_CRUSHER).unwrap();
    assert!(
        activate(
            &fresh,
            P0,
            migloz,
            destroy,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let destroyed = resolve_top(
        &activate(
            &fresh,
            P0,
            migloz,
            destroy,
            vec![Target::Object(hatchery)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        destroyed
            .find_on_battlefield(P1, &GOLIATH_HATCHERY)
            .is_none()
    );
    assert_eq!(oil_on(&destroyed, migloz), 2);
}

/// Necrogen Rotpriest: toxic 2; "Whenever a creature you control with toxic
/// deals combat damage to a player, that player gets an additional poison
/// counter." and "{1}{B}{G}: Target creature you control with toxic gains
/// deathtouch until end of turn."
#[test]
fn necrogen_rotpriest_adds_a_poison_counter_for_each_toxic_hit() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROGEN_ROTPRIEST, JAWBONE_DUELIST, BEAR_CUB])
        .build();
    let rotpriest = s.find_on_battlefield(P0, &NECROGEN_ROTPRIEST).unwrap();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(total_toxic(&s, rotpriest), 2);
    // The double striker hits twice: toxic 1 + 1 extra each time.
    let s1 = attack_until_trigger(&s, &[duelist]);
    let s1 = resolve_top(&s1);
    let s1 = advance_until(&s1, |s| {
        s.turn.step == Step::EndOfCombat || !s.stack.is_empty()
    });
    let s1 = if s1.stack.is_empty() {
        s1
    } else {
        resolve_top(&s1)
    };
    assert_eq!(s1.player(P1).poison(), 4);
    // A creature without toxic adds nothing.
    let s2 = attack_until_trigger(&s, &[cub]);
    assert_eq!(s2.player(P1).poison(), 0);
    assert!(s2.stack.is_empty());
}

/// Necrogen Rotpriest: the activated ability needs a creature with toxic.
#[test]
fn necrogen_rotpriest_gives_deathtouch_to_a_toxic_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROGEN_ROTPRIEST, JAWBONE_DUELIST, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let rotpriest = s.find_on_battlefield(P0, &NECROGEN_ROTPRIEST).unwrap();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, rotpriest, "gains deathtouch");
    assert!(
        activate(
            &s,
            P0,
            rotpriest,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rotpriest,
            i,
            vec![Target::Object(duelist)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(duelist, Keyword::Deathtouch));
}

/// Slaughter Singer: toxic 2; "Whenever another creature you control with
/// toxic attacks, it gets +1/+1 until end of turn."
#[test]
fn slaughter_singer_pumps_other_attacking_toxic_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAUGHTER_SINGER, JAWBONE_DUELIST, BEAR_CUB])
        .build();
    let singer = s.find_on_battlefield(P0, &SLAUGHTER_SINGER).unwrap();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(total_toxic(&s, singer), 2);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[singer, duelist, cub], P1);
    assert_eq!(s.stack.len(), 1, "one trigger: the other toxic creature");
    let s = resolve_top(&s);
    assert_eq!((s.power(duelist), s.toughness(duelist)), (Some(2), Some(2)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(2)));
    assert_eq!((s.power(singer), s.toughness(singer)), (Some(2), Some(2)));
}

/// Tainted Observer: flying, toxic 1; "Whenever another creature you
/// control enters, you may pay {2}. If you do, proliferate."
#[test]
fn tainted_observer_may_pay_two_to_proliferate() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[TAINTED_OBSERVER, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let observer = setup().find_on_battlefield(P0, &TAINTED_OBSERVER).unwrap();
    assert_eq!(total_toxic(&setup(), observer), 1);
    let bears = setup().find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_and_resolve(&setup(), &BEAR_CUB));
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    let paid = proliferate_choosing(&paid, vec![Target::Object(bears)]);
    assert_eq!(paid.power(bears), Some(4));
    let declined = pay(&s, P0, None);
    assert_eq!(declined.power(bears), Some(3));
}

/// Venser, Corpse Puppet: lifelink, toxic 1; "Whenever you proliferate,
/// choose one — If you don't control a creature named The Hollow Sentinel,
/// create The Hollow Sentinel...; or target artifact creature you control
/// gains flying and lifelink until end of turn."
#[test]
fn venser_creates_the_hollow_sentinel_once_or_gives_an_artifact_creature_flying_and_lifelink() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VENSER_CORPSE_PUPPET,
                COPPER_LONGLEGS,
                COPPER_LONGLEGS,
                EAGER_CONSTRUCT,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let venser = s.find_on_battlefield(P0, &VENSER_CORPSE_PUPPET).unwrap();
    let legs = s.find_all_on_battlefield(P0, &COPPER_LONGLEGS);
    let construct = s.find_on_battlefield(P0, &EAGER_CONSTRUCT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(venser, Keyword::Lifelink));
    assert_eq!(total_toxic(&s, venser), 1);
    let i = ability_index(&s, legs[0], "Proliferate");
    let proliferate = |s: &GameState, source: ObjectId| {
        let s = resolve_top(&activate(s, P0, source, i, vec![], Payment::from_pool()).unwrap());
        proliferate_choosing(&s, vec![])
    };
    let sentinels = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "The Hollow Sentinel")
            .count()
    };
    let s = proliferate(&s, legs[0]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    // Mode 1: only an artifact creature.
    let second = option(&s, P0, 1);
    assert!(
        apply(
            &second,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bear Cub isn't an artifact creature"
    );
    let second = resolve_top(&choose_targets(
        &second,
        P0,
        vec![Target::Object(construct)],
    ));
    assert!(second.has_keyword(construct, Keyword::Flying));
    assert!(second.has_keyword(construct, Keyword::Lifelink));
    assert_eq!(sentinels(&second), 0);
    // Mode 0: create The Hollow Sentinel; a second time makes none.
    let first = resolve_top(&option(&s, P0, 0));
    assert_eq!(sentinels(&first), 1);
    let sentinel = first
        .find_on_battlefield_named(P0, "The Hollow Sentinel")
        .unwrap();
    assert_eq!(
        (first.power(sentinel), first.toughness(sentinel)),
        (Some(3), Some(3))
    );
    let again = proliferate(&first, legs[1]);
    let again = resolve_top(&option(&again, P0, 0));
    assert_eq!(sentinels(&again), 1, "you already control one");
}

/// Vivisection Evangelist: vigilance; "Corrupted — When this creature
/// enters, if an opponent has three or more poison counters, destroy target
/// creature or planeswalker an opponent controls."
#[test]
fn vivisection_evangelist_destroys_a_creature_only_when_corrupted() {
    let setup = |poison: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[VIVISECTION_EVANGELIST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 3)
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let s = cast_and_resolve(&setup(3), &VIVISECTION_EVANGELIST);
    let evangelist = s.find_on_battlefield(P0, &VIVISECTION_EVANGELIST).unwrap();
    assert!(s.has_keyword(evangelist, Keyword::Vigilance));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let own = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(own)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature or planeswalker"
    );
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Two poison counters: no trigger.
    let s = cast_and_resolve(&setup(2), &VIVISECTION_EVANGELIST);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Kaito, Dancing Shadow: "Whenever one or more creatures you control deal
/// combat damage to a player, you may return one of them to its owner's
/// hand. If you do, you may activate loyalty abilities of Kaito twice this
/// turn rather than only once."
#[test]
fn kaito_returns_a_creature_to_activate_loyalty_abilities_twice() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[KAITO_DANCING_SHADOW, BEAR_CUB, GRIZZLY_BEARS])
            .unknown_library(P0, 8)
            .build()
    };
    let draws = |s: &GameState| -> usize {
        let kaito = s.find_on_battlefield(P0, &KAITO_DANCING_SHADOW).unwrap();
        let i = ability_index(s, kaito, "0: Draw a card");
        let mut s = advance_until(s, |s| s.turn.step == Step::PostcombatMain);
        let mut n = 0;
        while let Ok(next) = activate(&s, P0, kaito, i, vec![], Payment::default()) {
            s = resolve_top(&next);
            n += 1;
            assert!(n < 5);
        }
        n
    };
    let s = setup();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let triggered = attack_until_trigger(&s, &[cub, bears]);
    assert_eq!(triggered.stack.len(), 1, "one trigger for both creatures");
    let asked = resolve_top(&triggered);
    assert!(is_optional(&asked), "{:?}", asked.pending);
    // Return one of them: Kaito's loyalty abilities twice.
    let yes = option(&asked, P0, 1);
    let yes = match yes.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        }) => choose(&yes, P0, vec![cub]),
        _ => yes,
    };
    assert!(
        yes.find_in_hand(P0, &BEAR_CUB).is_some(),
        "returned: {:?} {:?}",
        yes.pending,
        yes.log
            .iter()
            .map(|l| l.render())
            .rev()
            .take(6)
            .collect::<Vec<_>>()
    );
    assert!(yes.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(draws(&yes), 2);
    // Declining leaves the usual once.
    let no = option(&asked, P0, 0);
    assert_eq!(draws(&no), 1);
}

/// Kaito's loyalty abilities as many times as allowed in the postcombat
/// main phase.
fn kaito_draws(s: &GameState) -> usize {
    let kaito = s.find_on_battlefield(P0, &KAITO_DANCING_SHADOW).unwrap();
    let i = ability_index(s, kaito, "0: Draw a card");
    let mut s = advance_until(s, |s| s.turn.step == Step::PostcombatMain);
    let mut n = 0;
    while let Ok(next) = activate(&s, P0, kaito, i, vec![], Payment::default()) {
        s = resolve_top(&next);
        n += 1;
        assert!(n < 5);
    }
    n
}

/// Answers Kaito's "you may return one of them" with yes, choosing `which`
/// if asked.
fn kaito_returns(s: &GameState, which: ObjectId) -> GameState {
    let s = option(&resolve_top(s), P0, 1);
    match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        }) => choose(&s, P0, vec![which]),
        _ => s,
    }
}

/// Kaito ruling: the trigger isn't additive. Returning a creature in each
/// combat damage step (first strike, then regular) still allows only two
/// loyalty activations this turn.
#[test]
fn kaito_twice_is_not_additive() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_DANCING_SHADOW, TUNDRA_WOLVES, BEAR_CUB])
        .unknown_library(P0, 8)
        .build();
    let wolves = s.find_on_battlefield(P0, &TUNDRA_WOLVES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_until_trigger(&s, &[wolves, cub]);
    let s = kaito_returns(&s, wolves);
    assert!(s.find_in_hand(P0, &TUNDRA_WOLVES).is_some());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = kaito_returns(&s, cub);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(kaito_draws(&s), 2);
}

/// Kaito: "If you do" — saying yes when none of those creatures is still
/// there returns nothing and gives no second activation.
#[test]
fn kaito_needs_a_creature_returned() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_DANCING_SHADOW, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 8)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut s = attack_until_trigger(&s, &[cub]);
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    // In response, the Cub dies.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(kaito_draws(&s), 1);
}

/// Whether the optional "you may" is waiting for an answer.
fn is_optional(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    )
}

/// Kaito, Dancing Shadow: "+1: Up to one target creature can't attack or
/// block until your next turn."
#[test]
fn kaito_plus_one_keeps_a_creature_from_attacking_or_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_DANCING_SHADOW, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kaito = s.find_on_battlefield(P0, &KAITO_DANCING_SHADOW).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let plus = ability_index(&s, kaito, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kaito,
            plus,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    // It can't block this turn.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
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
                    attacker: cub
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = block(&s, P1, giant, cub);
    // Nor attack on its controller's turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P0)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Another creature may.
    let _ = attack(&s, P1, &[giant], P0);
}

/// Kaito, Dancing Shadow: "0: Draw a card." and "−2: Create a 2/2
/// colorless Drone artifact creature token with deathtouch and "When this
/// token leaves the battlefield, each opponent loses 2 life and you gain 2
/// life.""
#[test]
fn kaito_draws_and_makes_a_drone() {
    let s = Scenario::new()
        .battlefield(P0, &[KAITO_DANCING_SHADOW])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let kaito = s.find_on_battlefield(P0, &KAITO_DANCING_SHADOW).unwrap();
    let minus = ability_index(&s, kaito, "−2:");
    let s = resolve_top(&activate(&s, P0, kaito, minus, vec![], Payment::default()).unwrap());
    let drone = s
        .find_on_battlefield_named(P0, "Drone Token")
        .expect("a Drone");
    assert_eq!((s.power(drone), s.toughness(drone)), (Some(2), Some(2)));
    assert!(s.has_keyword(drone, Keyword::Deathtouch));
    assert!(
        s.characteristics(drone)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    // It leaves: each opponent loses 2 life and you gain 2.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(drone)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Kaya, Intangible Slayer: hexproof; "+2: Each opponent loses 3 life and
/// you gain 3 life." and "0: You draw two cards. Then each opponent may
/// scry 1."
#[test]
fn kaya_drains_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_INTANGIBLE_SLAYER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_INTANGIBLE_SLAYER).unwrap();
    assert!(s.has_keyword(kaya, Keyword::Hexproof));
    let plus = ability_index(&s, kaya, "+2:");
    let drained = resolve_top(&activate(&s, P0, kaya, plus, vec![], Payment::default()).unwrap());
    assert_eq!((drained.player(P0).life, drained.player(P1).life), (23, 17));
    let zero = ability_index(&s, kaya, "0:");
    let drawn = resolve_top(&activate(&s, P0, kaya, zero, vec![], Payment::default()).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), 2);
    // The opponent, not Kaya's controller, is asked to scry.
    let Some(Decision::EffectChoice { player, .. }) = &drawn.pending else {
        panic!(
            "expected the opponent's scry choice, got {:?}",
            drawn.pending
        );
    };
    assert_eq!(*player, P1);
}

/// Kaya: "−3: Exile target creature or enchantment. If it wasn't an Aura,
/// create a token that's a copy of it, except it's a 1/1 white Spirit
/// creature with flying in addition to its other types."
/// Ruling: a permanent copying something makes a token of what it copied.
#[test]
fn kaya_copies_what_the_exiled_permanent_was_copying() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_INTANGIBLE_SLAYER])
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P1, &[CLONE])
        .mana(P1, ManaType::Blue, 4)
        .active_player(P1)
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P1, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P1, vec![angel]);
    let clone = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let kaya = s.find_on_battlefield(P0, &KAYA_INTANGIBLE_SLAYER).unwrap();
    let minus = ability_index(&s, kaya, "−3:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kaya,
            minus,
            vec![Target::Object(clone)],
            Payment::default(),
        )
        .unwrap(),
    );
    let copy = s
        .objects_matching(&ObjectFilter::creature().subtype("Spirit"), P0, None)
        .first()
        .copied()
        .expect("a Spirit copy");
    assert_eq!(s.characteristics(copy).unwrap().name, "Serra Angel");
}

#[test]
fn kaya_exiles_and_copies_a_non_aura_as_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_INTANGIBLE_SLAYER])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .attached(P1, &PACIFISM, P1, &BEAR_CUB)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_INTANGIBLE_SLAYER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let minus = ability_index(&s, kaya, "−3:");
    // A creature: exiled, and a Spirit copy for Kaya's controller.
    let s1 = resolve_top(
        &activate(
            &s,
            P0,
            kaya,
            minus,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s1.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let copy = s1
        .objects_matching(&ObjectFilter::creature().subtype("Spirit"), P0, None)
        .first()
        .copied()
        .expect("a Spirit copy of the Giant");
    assert_eq!(s1.object(copy).unwrap().card.name, "Hill Giant");
    assert_eq!((s1.power(copy), s1.toughness(copy)), (Some(1), Some(1)));
    assert!(s1.has_keyword(copy, Keyword::Flying));
    assert!(
        s1.characteristics(copy)
            .unwrap()
            .colors
            .contains(&Color::White)
    );
    assert!(
        !s1.characteristics(copy)
            .unwrap()
            .colors
            .contains(&Color::Red)
    );
    // An Aura: just exiled.
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            kaya,
            minus,
            vec![Target::Object(pacifism)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s2.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(
        s2.objects_matching(&ObjectFilter::creature().subtype("Spirit"), P0, None)
            .is_empty()
    );
}

/// Ria Ivor, Bane of Bladehold: "Battle cry" and "At the beginning of
/// combat on your turn, the next time target creature would deal combat
/// damage to one or more players this combat, prevent that damage. If
/// damage is prevented this way, create that many 1/1 colorless Phyrexian
/// Mite artifact creature tokens with toxic 1 and "This token can't
/// block.""
#[test]
fn ria_ivor_prevents_combat_damage_and_makes_that_many_mites() {
    let s = Scenario::new()
        .battlefield(P0, &[RIA_IVOR_BANE_OF_BLADEHOLD, BEAR_CUB])
        .build();
    let ria = s
        .find_on_battlefield(P0, &RIA_IVOR_BANE_OF_BLADEHOLD)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ria, cub], P1);
    // Battle cry: the Bear Cub gets +1/+0.
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(3));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
    } else {
        s
    };
    // Ria dealt her 3; the Bear Cub's 3 was prevented and became 3 Mites.
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(mites(&s, P0), 3);
}

/// Ria Ivor: the prevention lasts only through this combat, and only the
/// next damage of the chosen creature.
#[test]
fn ria_ivor_prevention_is_for_the_chosen_creature_only() {
    let s = Scenario::new()
        .battlefield(P0, &[RIA_IVOR_BANE_OF_BLADEHOLD, BEAR_CUB])
        .build();
    let ria = s
        .find_on_battlefield(P0, &RIA_IVOR_BANE_OF_BLADEHOLD)
        .unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    // Target Ria herself.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ria)]));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
    } else {
        s
    };
    assert_eq!(
        s.player(P1).life,
        18,
        "the Bear Cub's damage isn't prevented"
    );
    assert_eq!(mites(&s, P0), 0);
}

/// Ria Ivor: "this combat": a shield on a creature that didn't attack ends
/// with that combat (rule 511.2), even one without attackers, and never
/// prevents damage in a later combat.
#[test]
fn ria_ivor_prevention_ends_with_its_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[RIA_IVOR_BANE_OF_BLADEHOLD, BEAR_CUB])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let ria = s
        .find_on_battlefield(P0, &RIA_IVOR_BANE_OF_BLADEHOLD)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    // Turn 1: shield the Bear Cub, then attack with nothing.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[], P1);
    // Turn 3: Ria's trigger shields Ria; the Bear Cub attacks.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ria)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 18, "turn 1's shield is gone");
    assert_eq!(mites(&s, P0), 0);
}

/// Serum-Core Chimera: flying; "Whenever you cast a noncreature spell, put
/// an oil counter on this creature."
#[test]
fn serum_core_chimera_collects_oil_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SERUM_CORE_CHIMERA])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let chimera = s.find_on_battlefield(P0, &SERUM_CORE_CHIMERA).unwrap();
    assert!(s.has_keyword(chimera, Keyword::Flying));
    let creature = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(oil_on(&creature, chimera), 0);
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = resolve_top(&bolt);
    assert_eq!(oil_on(&bolt, chimera), 1);
}

/// Serum-Core Chimera: "Remove three oil counters from this creature: Draw
/// a card. Then you may discard a nonland card. When you discard a card
/// this way, this creature deals 3 damage to target creature or
/// planeswalker. Activate only as a sorcery."
#[test]
fn serum_core_chimera_cycles_oil_into_damage() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SERUM_CORE_CHIMERA])
            .counters(P0, &SERUM_CORE_CHIMERA, oil_counter(), 3)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST])
            .build()
    };
    let s = setup();
    let chimera = s.find_on_battlefield(P0, &SERUM_CORE_CHIMERA).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, chimera, "Remove three oil counters");
    let s = resolve_top(&activate(&s, P0, chimera, i, vec![], Payment::default()).unwrap());
    assert_eq!(oil_on(&s, chimera), 0);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    // A land can't be the discard.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Discard the Lightning Bolt: 3 damage to the Giant.
    let discarded = choose(&s, P0, vec![bolt]);
    assert!(matches!(
        discarded.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    let discarded = resolve_top(&choose_targets(&discarded, P0, vec![Target::Object(giant)]));
    assert!(discarded.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(discarded.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    // Declining the discard: no damage.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(declined.stack.is_empty());
}

/// Tyvar, Jubilant Brawler: "You may activate abilities of creatures you
/// control as though those creatures had haste."
#[test]
fn tyvar_lets_your_new_creatures_use_tap_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_JUBILANT_BRAWLER])
        .hand(P0, &[RUSTVINE_CULTIVATOR])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_and_resolve(&s, &RUSTVINE_CULTIVATOR);
    let cultivator = s.find_on_battlefield(P0, &RUSTVINE_CULTIVATOR).unwrap();
    let i = ability_index(&s, cultivator, "Put an oil counter");
    let s = resolve_top(&activate(&s, P0, cultivator, i, vec![], Payment::default()).unwrap());
    assert_eq!(oil_on(&s, cultivator), 1);
    // Without Tyvar it's summoning sick.
    let without = Scenario::new()
        .hand(P0, &[RUSTVINE_CULTIVATOR])
        .mana(P0, ManaType::Green, 1)
        .build();
    let without = cast_and_resolve(&without, &RUSTVINE_CULTIVATOR);
    let id = without
        .find_on_battlefield(P0, &RUSTVINE_CULTIVATOR)
        .unwrap();
    assert!(activate(&without, P0, id, i, vec![], Payment::default()).is_err());
}

/// Tyvar: "+1: Untap up to one target creature." and "−2: Mill three
/// cards, then you may return a creature card with mana value 2 or less
/// from your graveyard to the battlefield."
#[test]
fn tyvar_untaps_and_reanimates_a_cheap_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_JUBILANT_BRAWLER])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[SAVANNAH_LIONS, FOREST, HILL_GIANT, ISLAND])
        .build();
    let tyvar = s.find_on_battlefield(P0, &TYVAR_JUBILANT_BRAWLER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plus = ability_index(&s, tyvar, "+1:");
    let untapped = resolve_top(
        &activate(
            &s,
            P0,
            tyvar,
            plus,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!untapped.object(cub).unwrap().tapped);
    let minus = ability_index(&s, tyvar, "−2:");
    let s = resolve_top(&activate(&s, P0, tyvar, minus, vec![], Payment::default()).unwrap());
    // Milled the Lions, a Forest and a Hill Giant: creature cards with mana
    // value 2 or less are the Bears (2) and the Lions (1), not the Giants.
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let _ = bears;
}

/// Bladehold War-Whip: For Mirrodin!, "Equip abilities you activate of
/// other Equipment cost {1} less to activate." and "Equipped creature has
/// double strike."
#[test]
fn bladehold_war_whip_makes_other_equip_abilities_cheaper() {
    let setup = |with_whip: bool| {
        let mut b = vec![GOLDWARDENS_HELM, BEAR_CUB];
        if with_whip {
            b.push(BLADEHOLD_WAR_WHIP);
        }
        Scenario::new()
            .battlefield(P0, &b)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let equip = |s: &GameState| {
        let helm = s.find_on_battlefield(P0, &GOLDWARDENS_HELM).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let i = ability_index(s, helm, "Equip");
        activate(
            s,
            P0,
            helm,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
    };
    // Equip {1}{W} costs {W} with the War-Whip; the one mana is too little
    // without it.
    assert!(equip(&setup(true)).is_ok());
    assert!(equip(&setup(false)).is_err());
    // Its own equip ability isn't reduced.
    let s = Scenario::new()
        .battlefield(P0, &[BLADEHOLD_WAR_WHIP, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let whip = s.find_on_battlefield(P0, &BLADEHOLD_WAR_WHIP).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, whip, "Equip");
    assert!(
        activate(
            &s,
            P0,
            whip,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "{{3}}{{R}}{{W}} needs five mana"
    );
}

/// Bladehold War-Whip: For Mirrodin! and double strike on the equipped
/// creature.
#[test]
fn bladehold_war_whip_comes_with_a_double_striking_rebel() {
    let s = Scenario::new()
        .hand(P0, &[BLADEHOLD_WAR_WHIP])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let (s, whip, rebel) = equipment_with_rebel(&s, &BLADEHOLD_WAR_WHIP);
    assert!(s.has_keyword(rebel, Keyword::DoubleStrike));
    assert_eq!(s.object(whip).unwrap().attached_to, Some(rebel));
}

/// Casts an Equipment with For Mirrodin! from hand and resolves the spell
/// and the trigger: the Equipment and its Rebel.
fn equipment_with_rebel(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast_and_resolve(s, card));
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    let rebel = s.object(equipment).unwrap().attached_to.expect("attached");
    assert_eq!(s.characteristics(rebel).unwrap().name, "Rebel Token");
    (s, equipment, rebel)
}

/// Kethek, Crucible Goliath: at your end step, sacrifice another creature
/// to reveal until a nonlegendary creature card with lesser mana value.
fn kethek_end_step(battlefield: &[OracleId], library: &[OracleId]) -> GameState {
    let mut on = vec![KETHEK_CRUCIBLE_GOLIATH];
    on.extend_from_slice(battlefield);
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &on)
        .library(P0, library)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    resolve_top(&s)
}

fn library_names(s: &GameState, p: PlayerId) -> Vec<String> {
    s.player(p)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

#[test]
fn kethek_finds_a_nonlegendary_creature_with_lesser_mana_value() {
    let s = kethek_end_step(
        &[SERRA_ANGEL],
        &[
            KETHEK_CRUCIBLE_GOLIATH,
            SERRA_ANGEL,
            FOREST,
            BEAR_CUB,
            SAVANNAH_LIONS,
        ],
    );
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(declined.player(P0).library.len(), 5);
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "not the legendary Kethek (4), not the Angel (5, not lesser)"
    );
    let library = library_names(&s, P0);
    assert_eq!(library[0], "Savannah Lions", "the rest went to the bottom");
    assert_eq!(library.len(), 4);
}

/// Nothing has a mana value less than 0 (rule 202.3): sacrificing an
/// Ornithopter reveals the whole library and puts it all on the bottom.
#[test]
fn kethek_finds_nothing_below_mana_value_zero() {
    let s = kethek_end_step(&[ORNITHOPTER], &[ORNITHOPTER, BEAR_CUB]);
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = choose(&s, P0, vec![thopter]);
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}
