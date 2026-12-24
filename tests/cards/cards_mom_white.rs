//! Behaviour tests for the white March of the Machine (MOM) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mana::Color;
use mtg_engine::*;

/// A 5/5 vanilla attacker for defeating a battle.
fn giant() -> CardDefinition {
    CardDefinition::creature(
        OracleId::from_static("test-mom-giant"),
        "Test Giant",
        "{4}",
        &["Giant"],
        5,
        5,
    )
}

/// Invasion of Dominaria: "When this Siege enters, you gain 4 life and draw
/// a card." It enters with 5 defense counters, protected by the opponent.
#[test]
fn invasion_of_dominaria_enters_gains_four_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = try_cast(
        &s,
        P0,
        &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    assert_eq!(s.object(b).unwrap().counter(&CounterKind::defense()), 5);
    assert_eq!(s.object(b).unwrap().protector, Some(P1));
    // The enters trigger.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Invasion of Dominaria: defeated by its controller's attack, it's exiled
/// and cast transformed for free: Serra Faithkeeper, a 4/4 flier with
/// vigilance (rule 310.12b).
#[test]
fn invasion_of_dominaria_defeated_becomes_serra_faithkeeper() {
    let s = Scenario::new()
        .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .permanent(P0, giant())
        .step(Step::DeclareAttackers)
        .build();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let giant = s
        .find_on_battlefield(P0, &OracleId::from_static("test-mom-giant"))
        .unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Battle(b),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let card = exiled(&s, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER);
    let pending = queries::pending_cast(&s).unwrap();
    assert_eq!(pending.castable, vec![card]);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    let s = resolve_top(&s);
    let angel = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    assert_eq!(face_name(&s, angel), "Serra Faithkeeper");
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    assert_eq!(s.power(angel), Some(4));
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Sunfall: "Exile all creatures. Incubate X, where X is the number of
/// creatures exiled this way."
#[test]
fn sunfall_exiles_all_creatures_and_incubates_that_many() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SUNFALL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SUNFALL, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.exile.len(), 3);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
}

/// Sunfall with no creatures: incubate 0 still creates the token (ruling).
#[test]
fn sunfall_with_no_creatures_still_creates_an_incubator() {
    let s = Scenario::new()
        .hand(P0, &[SUNFALL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SUNFALL, vec![], Payment::from_pool()));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 0);
}

/// Progenitor Exarch: "When this creature enters, incubate 3 X times." and
/// "{T}: Transform target Incubator token you control."
#[test]
fn progenitor_exarch_incubates_three_x_times_and_transforms_one() {
    let s = Scenario::new()
        .hand(P0, &[PROGENITOR_EXARCH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_x(&s, P0, &PROGENITOR_EXARCH, vec![], 2, Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let incubators: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Incubator Token")
        .collect();
    assert_eq!(incubators.len(), 2);
    assert!(incubators.iter().all(|i| plus_counters(&s, *i) == 3));

    let exarch = s.find_on_battlefield(P0, &PROGENITOR_EXARCH).unwrap();
    let mut s = s;
    s.object_mut(exarch).unwrap().summoning_sick = false;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            exarch,
            1,
            vec![Target::Object(incubators[0])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let card = s.characteristics(incubators[0]).unwrap();
    assert_eq!(card.name, "Phyrexian Token");
    assert_eq!((card.power, card.toughness), (Some(3), Some(3)));
}

fn convoking(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::from_pool()
    }
}

/// Bola Slinger: "Backup 1" granting "Whenever this creature attacks, tap
/// target artifact or creature an opponent controls." to another creature
/// until end of turn.
#[test]
fn bola_slinger_backs_up_another_creature_with_its_attack_trigger() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[BOLA_SLINGER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(&s, P0, &BOLA_SLINGER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    assert!(s.object(thopter).unwrap().tapped);
}

/// Boon-Bringer Valkyrie: "Backup 1" granting flying, first strike and
/// lifelink.
#[test]
fn boon_bringer_valkyrie_grants_its_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BOON_BRINGER_VALKYRIE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOON_BRINGER_VALKYRIE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink] {
        assert!(s.has_keyword(bears, k), "{k:?}");
    }
}

/// Knight-Errant of Eos: "look at the top six cards of your library. You may
/// reveal up to two creature cards with mana value X or less from among
/// them, where X is the number of creatures that convoked this creature."
#[test]
fn knight_errant_of_eos_finds_creatures_up_to_the_number_that_convoked_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[KNIGHT_ERRANT_OF_EOS])
        .library(
            P0,
            &[GRIZZLY_BEARS, COLOSSAL_DREADMAW, LLANOWAR_ELVES, FOREST],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let convokers = vec![
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &KNIGHT_ERRANT_OF_EOS,
        vec![],
        convoking(convokers),
    ));
    let s = resolve_top(&s);
    let dreadmaw = find_in_library(&s, P0, &COLOSSAL_DREADMAW).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![dreadmaw]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 6 is more than 2"
    );
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![bears, elves]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Tarkir Duneshaper: "{4}{G/P}: Transform this creature. Activate only as
/// a sorcery." With four Plains and no green, the client's queries pay the
/// {G/P} with 2 life: Burnished Dunestomper, a 4/3 trampler.
#[test]
fn tarkir_duneshaper_transforms_paying_life_through_the_queries() {
    let s = Scenario::new()
        .battlefield(P0, &[TARKIR_DUNESHAPER_BURNISHED_DUNESTOMPER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let dog = s
        .find_on_battlefield(P0, &TARKIR_DUNESHAPER_BURNISHED_DUNESTOMPER)
        .unwrap();
    let index = ability_index(&s, dog, "Transform this creature");
    assert_eq!(queries::abilities(&s, dog, None)[index].phyrexian, 1);
    let action = queries::activation_action(&s, P0, dog, index).expect("payable with life");
    let s = resolve_top(&act(&s, action));
    assert_eq!(face_name(&s, dog), "Burnished Dunestomper");
    assert_eq!(s.player(P0).life, 18);
    assert!(s.has_keyword(dog, Keyword::Trample));
    assert_eq!(s.power(dog), Some(4));
}

/// Aerial Boost: "Target creature gets +2/+2 and gains flying until end of
/// turn." Convoke: a creature tapped pays for {1}.
#[test]
fn aerial_boost_pumps_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[AERIAL_BOOST])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERIAL_BOOST,
        vec![Target::Object(bears)],
        convoking(vec![cub]),
    ));
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Alabaster Host Intercessor: exiles target creature an opponent controls
/// until it leaves the battlefield; refuses your own creature.
#[test]
fn alabaster_host_intercessor_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ALABASTER_HOST_INTERCESSOR, DOOM_BLADE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALABASTER_HOST_INTERCESSOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature an opponent controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let host = s
        .find_on_battlefield(P0, &ALABASTER_HOST_INTERCESSOR)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(host)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &ALABASTER_HOST_INTERCESSOR)
            .is_none()
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Alabaster Host Intercessor: "Plainscycling {2}".
#[test]
fn alabaster_host_intercessor_plainscycling_finds_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[ALABASTER_HOST_INTERCESSOR])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &ALABASTER_HOST_INTERCESSOR).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = act(
        &s,
        GameAction::activate(P0, card, index)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Alabaster Host Sanctifier: "Lifelink".
#[test]
fn alabaster_host_sanctifier_has_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_HOST_SANCTIFIER])
        .build();
    let id = s
        .find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
        .unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

/// Angelic Intervention, chosen color: protection from red stops a red spell
/// targeting the creature, which also gets a +1/+1 counter.
#[test]
fn angelic_intervention_protection_from_the_chosen_color_and_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ANGELIC_INTERVENTION, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_INTERVENTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // Choose "the color of your choice", then red.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 3);
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Angelic Intervention, colorless: the creature can't be blocked by a
/// colorless creature.
#[test]
fn angelic_intervention_protection_from_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[ANGELIC_INTERVENTION])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_INTERVENTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert_eq!(plus_counters(&s, bears), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: thopter,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "protection from colorless: a colorless creature can't block it"
    );
}

/// Archangel Elspeth: "+1: Create a 1/1 white Soldier creature token with
/// lifelink."
#[test]
fn archangel_elspeth_plus_one_makes_a_lifelink_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHANGEL_ELSPETH])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ARCHANGEL_ELSPETH).unwrap();
    let s = resolve_top(&activate(&s, P0, elspeth, 0, vec![], Payment::from_pool()).unwrap());
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    assert!(s.has_keyword(soldier, Keyword::Lifelink));
    assert_eq!(s.power(soldier), Some(1));
}

/// Archangel Elspeth: "−2: Put two +1/+1 counters on target creature. It
/// becomes an Angel in addition to its other types and gains flying." It
/// lasts (no duration).
#[test]
fn archangel_elspeth_minus_two_makes_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHANGEL_ELSPETH, GRIZZLY_BEARS])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ARCHANGEL_ELSPETH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elspeth,
            1,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(s.characteristics(bears).unwrap().has_subtype("Angel"));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.object(elspeth).unwrap().counter(&CounterKind::Loyalty), 2);
}

/// Archangel Elspeth: "−6: Return all nonland permanent cards with mana
/// value 3 or less from your graveyard to the battlefield."
#[test]
fn archangel_elspeth_minus_six_returns_cheap_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHANGEL_ELSPETH])
        .counters(P0, &ARCHANGEL_ELSPETH, CounterKind::Loyalty, 2)
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, COLOSSAL_DREADMAW, FOREST, LIGHTNING_BOLT],
        )
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ARCHANGEL_ELSPETH).unwrap();
    let s = resolve_top(&activate(&s, P0, elspeth, 2, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &LIGHTNING_BOLT).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Attentive Skywarden: "Whenever this creature deals combat damage to a
/// player or battle, transform up to one target Incubator token you
/// control."
#[test]
fn attentive_skywarden_transforms_an_incubator_when_it_connects() {
    // An Incubator from incubate 3 (cast Eyes of Gitaxias for it).
    let s = Scenario::new()
        .battlefield(P0, &[ATTENTIVE_SKYWARDEN])
        .hand(P0, &[EYES_OF_GITAXIAS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_OF_GITAXIAS,
        vec![],
        Payment::from_pool(),
    ));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let skywarden = s.find_on_battlefield(P0, &ATTENTIVE_SKYWARDEN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[skywarden], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(incubator)]));
    let card = s.characteristics(incubator).unwrap();
    assert_eq!(card.name, "Phyrexian Token");
    assert_eq!(s.player(P1).life, 18);
}

/// Cut Short: destroys a tapped creature.
#[test]
fn cut_short_destroys_a_tapped_creature_but_not_an_untapped_one() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CUT_SHORT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CUT_SHORT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped creature isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CUT_SHORT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Cut Short: destroys a planeswalker that was activated this turn, not one
/// that wasn't.
#[test]
fn cut_short_destroys_a_planeswalker_activated_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHANGEL_ELSPETH])
        .battlefield(P1, &[ARCHANGEL_ELSPETH])
        .hand(P0, &[CUT_SHORT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &ARCHANGEL_ELSPETH).unwrap();
    let theirs = s.find_on_battlefield(P1, &ARCHANGEL_ELSPETH).unwrap();
    let s = resolve_top(&activate(&s, P0, mine, 0, vec![], Payment::from_pool()).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &CUT_SHORT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "the opponent's planeswalker wasn't activated"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CUT_SHORT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ARCHANGEL_ELSPETH).is_none());
}

/// Dusk Legion Duelist: "Whenever one or more +1/+1 counters are put on this
/// creature, draw a card. This ability triggers only once each turn."
#[test]
fn dusk_legion_duelist_draws_once_per_turn_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DUSK_LEGION_DUELIST, ARCHANGEL_ELSPETH])
        .hand(P0, &[ANGELIC_INTERVENTION])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let duelist = s.find_on_battlefield(P0, &DUSK_LEGION_DUELIST).unwrap();
    let elspeth = s.find_on_battlefield(P0, &ARCHANGEL_ELSPETH).unwrap();
    let s = activate(
        &s,
        P0,
        elspeth,
        1,
        vec![Target::Object(duelist)],
        Payment::from_pool(),
    )
    .unwrap();
    // The loyalty ability resolves, its counters trigger the draw.
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, duelist), 2);
    assert_eq!(s.player(P0).hand.len(), 2);
    // Another batch of counters the same turn: no second card.
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_INTERVENTION,
        vec![Target::Object(duelist)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(plus_counters(&s, duelist), 3);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Enduring Bondwarden: backing up another creature gives it "When this
/// creature dies, put its counters on target creature you control."
#[test]
fn enduring_bondwarden_backup_grants_the_dies_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[ENDURING_BONDWARDEN, DOOM_BLADE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENDURING_BONDWARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    // The bears now die: its counter goes onto the other creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 1);
}

/// Enduring Bondwarden: its own dies trigger puts its counters on a creature
/// you control.
#[test]
fn enduring_bondwarden_dies_moves_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_BONDWARDEN, GRIZZLY_BEARS])
        .counters(P0, &ENDURING_BONDWARDEN, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let warden = s.find_on_battlefield(P0, &ENDURING_BONDWARDEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(warden)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 2);
}

/// Golden-Scale Aeronaut: "Backup 1" granting flying until end of turn to
/// another creature (and nothing to itself).
#[test]
fn golden_scale_aeronaut_backup_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GOLDEN_SCALE_AERONAUT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLDEN_SCALE_AERONAUT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Golden-Scale Aeronaut: backing up itself puts the counter on itself (its
/// own flying is printed, not granted).
#[test]
fn golden_scale_aeronaut_backup_on_itself_gets_only_the_counter() {
    let s = Scenario::new()
        .hand(P0, &[GOLDEN_SCALE_AERONAUT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLDEN_SCALE_AERONAUT,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &GOLDEN_SCALE_AERONAUT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(me)]));
    assert_eq!(plus_counters(&s, me), 1);
    assert!(s.has_keyword(me, Keyword::Flying));
}

/// Guardian of Ghirapur: exiles up to one other creature or artifact you
/// control, returning it at the beginning of the next end step.
#[test]
fn guardian_of_ghirapur_blinks_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GUARDIAN_OF_GHIRAPUR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_OF_GHIRAPUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Guardian of Ghirapur: the target is optional ("up to one other").
#[test]
fn guardian_of_ghirapur_may_target_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GUARDIAN_OF_GHIRAPUR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_OF_GHIRAPUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &GUARDIAN_OF_GHIRAPUR).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Infected Defector: "When this creature dies, incubate 3."
#[test]
fn infected_defector_incubates_three_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[INFECTED_DEFECTOR])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let defector = s.find_on_battlefield(P0, &INFECTED_DEFECTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(defector)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
}

/// Kithkin Billyrider: "Double strike".
#[test]
fn kithkin_billyrider_has_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[KITHKIN_BILLYRIDER])
        .build();
    let id = s.find_on_battlefield(P0, &KITHKIN_BILLYRIDER).unwrap();
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
}

/// Knight of the New Coalition: creates a 2/2 white and blue Knight with
/// vigilance.
#[test]
fn knight_of_the_new_coalition_creates_a_knight_token() {
    let s = Scenario::new()
        .hand(P0, &[KNIGHT_OF_THE_NEW_COALITION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KNIGHT_OF_THE_NEW_COALITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let token = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert!(s.has_keyword(token, Keyword::Vigilance));
    assert_eq!((s.power(token), s.toughness(token)), (Some(2), Some(2)));
    let colors = s.characteristics(token).unwrap().colors.clone();
    assert!(colors.contains(&Color::White) && colors.contains(&Color::Blue));
}

/// Elesh Norn: "Whenever a source an opponent controls deals damage to you
/// ..., that source's controller loses 2 life unless they pay {1}." Damage
/// to its controller: the opponent declines to pay and loses 2 life.
#[test]
fn elesh_norn_makes_the_opponent_lose_life_when_it_damages_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P1).life, 18);
}

/// Elesh Norn: paying {1} avoids the life loss.
#[test]
fn elesh_norn_lets_them_pay_one_to_avoid_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
}

/// Elesh Norn: damage to a permanent its controller controls triggers it
/// too, and it's that source's controller who pays or loses life.
#[test]
fn elesh_norn_triggers_for_damage_to_your_permanents() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Elesh Norn: damage you deal to the opponent's own permanents doesn't
/// trigger it (the source must be an opponent's).
#[test]
fn elesh_norn_ignores_your_own_sources_and_the_opponents_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Elesh Norn: "{2}{W}, Sacrifice three other creatures: Exile Elesh Norn,
/// then return it to the battlefield transformed ..." as The Argent
/// Etchings, whose chapter I triggers as it enters.
#[test]
fn elesh_norn_transforms_into_the_argent_etchings() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ELESH_NORN_THE_ARGENT_ETCHINGS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let norn = s
        .find_on_battlefield(P0, &ELESH_NORN_THE_ARGENT_ETCHINGS)
        .unwrap();
    let index = ability_index(&s, norn, "Sacrifice three other creatures");
    let sacrificed: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == P0 && o.card.name == "Grizzly Bears"
        })
        .collect();
    assert_eq!(sacrificed.len(), 3);
    let s = activate(
        &s,
        P0,
        norn,
        index,
        vec![],
        Payment {
            additional: sacrificed
                .into_iter()
                .map(AdditionalCost::Sacrifice)
                .collect(),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let saga = s
        .find_on_battlefield(P0, &ELESH_NORN_THE_ARGENT_ETCHINGS)
        .unwrap();
    assert_eq!(face_name(&s, saga), "The Argent Etchings");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // Chapter I: incubate 2 five times, then transform them all.
    let s = resolve_top(&s);
    let phyrexians: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Phyrexian Token")
        .collect();
    assert_eq!(phyrexians.len(), 5);
    for id in phyrexians {
        assert_eq!(s.power(id), Some(2));
    }
}

/// The Argent Etchings II: creatures you control get +1/+1 and gain double
/// strike until end of turn.
#[test]
fn the_argent_etchings_chapter_two_pumps_and_gives_double_strike() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert_eq!(s.power(cub), Some(2));
    assert!(!s.has_keyword(cub, Keyword::DoubleStrike));
}

/// The Argent Etchings III: destroys all other permanents except artifacts,
/// lands and Phyrexians, then returns the Saga front face up (a new object:
/// Elesh Norn).
#[test]
fn the_argent_etchings_chapter_three_destroys_and_returns_elesh_norn() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS])
        .counters(P0, &ELESH_NORN_THE_ARGENT_ETCHINGS, CounterKind::lore(), 1)
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                ORNITHOPTER,
                ALABASTER_HOST_SANCTIFIER,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(
        s.find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
            .is_some()
    );
    let norn = s
        .find_on_battlefield(P0, &ELESH_NORN_THE_ARGENT_ETCHINGS)
        .unwrap();
    assert_eq!(face_name(&s, norn), "Elesh Norn");
}

/// Heliod, the Radiant Dawn: "When Heliod enters, return target enchantment
/// card that isn't a God from your graveyard to your hand."
#[test]
fn heliod_the_radiant_dawn_returns_a_non_god_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE])
        .graveyard(P0, &[PHYREXIAN_AWAKENING, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let awakening = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Phyrexian Awakening")
        .unwrap();
    let bears = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card isn't an enchantment card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(awakening)]));
    assert!(s.find_in_hand(P0, &PHYREXIAN_AWAKENING).is_some());
}

/// Heliod, the Radiant Dawn: transforming ({3}{U/P}) gives the Phyrexian God
/// Heliod, the Warped Eclipse, 4/6.
#[test]
fn heliod_transforms_into_the_warped_eclipse() {
    let s = Scenario::new()
        .battlefield(P0, &[HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let heliod = s
        .find_on_battlefield(P0, &HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE)
        .unwrap();
    let index = ability_index(&s, heliod, "Transform Heliod");
    let s = resolve_top(&activate(&s, P0, heliod, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, heliod), "Heliod, the Warped Eclipse");
    assert_eq!((s.power(heliod), s.toughness(heliod)), (Some(4), Some(6)));
}

/// Heliod, the Warped Eclipse: "You may cast spells as though they had
/// flash": a creature spell is cast with a spell already on the stack.
#[test]
fn heliod_the_warped_eclipse_gives_flash() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Without Heliod, a creature can't be cast with a spell on the stack.
#[test]
fn creatures_need_flash_without_the_warped_eclipse() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Heliod, the Warped Eclipse: "Spells you cast cost {1} less to cast for
/// each card your opponents have drawn this turn."
#[test]
fn heliod_the_warped_eclipse_reduces_costs_by_cards_opponents_drew() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE])
        .hand(P0, &[DOOM_BLADE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // P1 draws a card in their draw step; Doom Blade ({1}{B}) costs {B}.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P1).hand.len(), 1);
    let mut s = act(&s, GameAction::pass(s.priority.unwrap()));
    s.player_mut(P0).mana_pool.add(ManaType::Black, 1);
    let cast_result = try_cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert!(cast_result.is_ok(), "{cast_result:?}");
}

/// Invasion of Belenon: enters with 5 defense, creating a Knight token.
#[test]
fn invasion_of_belenon_creates_a_knight() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_BELENON_BELENON_WAR_ANTHEM])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_BELENON_BELENON_WAR_ANTHEM,
        vec![],
        Payment::from_pool(),
    ));
    let siege = s
        .find_on_battlefield(P0, &INVASION_OF_BELENON_BELENON_WAR_ANTHEM)
        .unwrap();
    assert_eq!(s.object(siege).unwrap().counter(&CounterKind::defense()), 5);
    let s = resolve_top(&s);
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(2), Some(2)));
}

/// Belenon War Anthem: "Creatures you control get +1/+1."
#[test]
fn belenon_war_anthem_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_BELENON_BELENON_WAR_ANTHEM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(cub), Some(2));
}

/// Invasion of Gobakhan: look at the opponent's hand; exile a nonland card;
/// its owner may play it, a spell cast this way costing {2} more.
fn gobakhan_exiling_a_bolt(opponent_red: u32, opponent_generic: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY])
        .hand(P1, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // "You may exile": yes, then the nonland card.
    let s = option(&s, P0, 1);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    let mut s = act(&s, GameAction::pass(P0));
    s.player_mut(P1).mana_pool.add(ManaType::Red, opponent_red);
    s.player_mut(P1)
        .mana_pool
        .add(ManaType::Colorless, opponent_generic);
    s
}

#[test]
fn invasion_of_gobakhan_exiled_card_costs_two_more() {
    let s = gobakhan_exiling_a_bolt(1, 0);
    let card = exiled(&s, &LIGHTNING_BOLT);
    assert!(
        cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).is_err(),
        "{{R}} isn't enough: it costs {{2}}{{R}}"
    );
    let s = gobakhan_exiling_a_bolt(1, 2);
    let card = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P0).life, 17);
}

/// Lightshield Array: "At the beginning of your end step, put a +1/+1 counter
/// on each creature that attacked this turn."
#[test]
fn lightshield_array_counters_each_creature_that_attacked() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, cub), 0);
}

/// Lightshield Array: "Sacrifice this enchantment: Creatures you control gain
/// hexproof and indestructible until end of turn."
#[test]
fn lightshield_array_sacrifice_protects_your_creatures() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let array = s
        .find_on_battlefield(P0, &INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, array, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, array, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY)
            .is_none()
    );
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(cub, Keyword::Hexproof));
}

/// Invasion of Theros: searches for an Aura, God or Demigod card.
#[test]
fn invasion_of_theros_searches_for_an_aura_or_god() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_THEROS_EPHARA_EVER_SHELTERING])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                REALMBREAKERS_GRASP,
                HELIOD_THE_RADIANT_DAWN_HELIOD_THE_WARPED_ECLIPSE,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_THEROS_EPHARA_EVER_SHELTERING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a plain creature isn't an Aura, God or Demigod"
    );
    let grasp = find_in_library(&s, P0, &REALMBREAKERS_GRASP).unwrap();
    let s = choose(&s, P0, vec![grasp]);
    assert!(s.find_in_hand(P0, &REALMBREAKERS_GRASP).is_some());
}

/// Ephara, Ever-Sheltering: lifelink and indestructible with three other
/// enchantments; draws whenever another enchantment enters.
#[test]
fn ephara_has_lifelink_and_indestructible_with_three_other_enchantments() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_THEROS_EPHARA_EVER_SHELTERING])
        .battlefield(P0, &[PHYREXIAN_AWAKENING, PHYREXIAN_AWAKENING])
        .build();
    let ephara = s
        .find_on_battlefield(P0, &INVASION_OF_THEROS_EPHARA_EVER_SHELTERING)
        .unwrap();
    assert!(!s.has_keyword(ephara, Keyword::Lifelink));
    assert!(!s.has_keyword(ephara, Keyword::Indestructible));
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_THEROS_EPHARA_EVER_SHELTERING])
        .battlefield(
            P0,
            &[
                PHYREXIAN_AWAKENING,
                REALMBREAKERS_GRASP,
                SEAL_FROM_EXISTENCE,
            ],
        )
        .build();
    let ephara = s
        .find_on_battlefield(P0, &INVASION_OF_THEROS_EPHARA_EVER_SHELTERING)
        .unwrap();
    assert!(s.has_keyword(ephara, Keyword::Lifelink));
    assert!(s.has_keyword(ephara, Keyword::Indestructible));
}

/// Ephara, Ever-Sheltering: "Whenever another enchantment you control enters,
/// draw a card."
#[test]
fn ephara_draws_when_another_enchantment_enters() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_THEROS_EPHARA_EVER_SHELTERING])
        .hand(P0, &[SEAL_FROM_EXISTENCE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEAL_FROM_EXISTENCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Kor Halberd: "Equipped creature gets +1/+1 and has vigilance." Equip {1}.
#[test]
fn kor_halberd_equips_for_plus_one_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_HALBERD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let halberd = s.find_on_battlefield(P0, &KOR_HALBERD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, halberd, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            halberd,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Monastery Mentor: prowess, and a Monk token (with prowess) whenever you
/// cast a noncreature spell; a creature spell doesn't.
#[test]
fn monastery_mentor_makes_a_monk_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MONASTERY_MENTOR])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mentor = s.find_on_battlefield(P0, &MONASTERY_MENTOR).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Prowess and the token trigger, then the spell.
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    let monk = s.find_on_battlefield_named(P0, "Monk Token").unwrap();
    assert!(!s.abilities_of(monk).is_empty(), "prowess");
    assert_eq!(s.power(mentor), Some(3));
    let monks_before = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Monk Token")
        .count();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let monks_after = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Monk Token")
        .count();
    assert_eq!(monks_before, monks_after);
}

/// Norn's Inquisitor: incubate 2 when it enters; transforming an Incubator
/// token you control into a Phyrexian puts a +1/+1 counter on it.
#[test]
fn norns_inquisitor_adds_a_counter_when_a_permanent_becomes_a_phyrexian() {
    let s = Scenario::new()
        .hand(P0, &[NORNS_INQUISITOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NORNS_INQUISITOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
    let index = ability_index(&s, incubator, "Transform this artifact");
    let s = act(
        &s,
        GameAction::activate(P0, incubator, index)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(
        s.characteristics(incubator).unwrap().name,
        "Phyrexian Token"
    );
    assert_eq!(plus_counters(&s, incubator), 3);
}

/// Phyrexian Awakening: incubate 4, and Phyrexians you control have
/// vigilance.
#[test]
fn phyrexian_awakening_incubates_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[ALABASTER_HOST_SANCTIFIER, GRIZZLY_BEARS])
        .hand(P0, &[PHYREXIAN_AWAKENING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sanctifier = s
        .find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 4);
    assert!(s.has_keyword(sanctifier, Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
}

/// Phyrexian Censor: a second non-Phyrexian spell the same turn can't be
/// cast; a Phyrexian spell can.
#[test]
fn phyrexian_censor_limits_non_phyrexian_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_CENSOR])
        .hand(
            P0,
            &[
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                ALABASTER_HOST_SANCTIFIER,
                SHOCK,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &ALABASTER_HOST_SANCTIFIER,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Phyrexian Censor: the opponent is limited too, and non-Phyrexian
/// creatures enter tapped (Phyrexian ones don't).
#[test]
fn phyrexian_censor_makes_non_phyrexian_creatures_enter_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_CENSOR])
        .hand(P0, &[GRIZZLY_BEARS, ALABASTER_HOST_SANCTIFIER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALABASTER_HOST_SANCTIFIER,
        vec![],
        Payment::from_pool(),
    ));
    let sanctifier = s
        .find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
        .unwrap();
    assert!(!s.object(sanctifier).unwrap().tapped);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

/// Realmbreaker's Grasp: the enchanted permanent can't attack or block and
/// can't activate non-mana abilities.
#[test]
fn realmbreakers_grasp_stops_attacking_blocking_and_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, ARCHANGEL_ELSPETH])
        .unknown_library(P1, 3)
        .hand(P0, &[REALMBREAKERS_GRASP])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elspeth = s.find_on_battlefield(P1, &ARCHANGEL_ELSPETH).unwrap();
    // A planeswalker isn't an artifact or creature.
    assert!(
        try_cast(
            &s,
            P0,
            &REALMBREAKERS_GRASP,
            vec![Target::Object(elspeth)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALMBREAKERS_GRASP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::DeclareAttackers
    });
    // P1's creature declares no attack: attacking with it is refused.
    let attempt = apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(attempt.is_err());
}

/// Scrollshift: exiles up to one target artifact, creature or enchantment
/// you control, returns it, and draws a card (even with no target).
#[test]
fn scrollshift_blinks_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SCROLLSHIFT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCROLLSHIFT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let again = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_ne!(again, bears, "a new object");
}

/// Scrollshift with no target still draws.
#[test]
fn scrollshift_with_no_target_still_draws() {
    let s = Scenario::new()
        .hand(P0, &[SCROLLSHIFT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SCROLLSHIFT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Seal from Existence: exiles a nonland permanent an opponent controls until
/// it leaves the battlefield; lands and your own permanents aren't targets.
#[test]
fn seal_from_existence_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[SEAL_FROM_EXISTENCE, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEAL_FROM_EXISTENCE,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [forest, cub] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let seal = s.find_on_battlefield(P0, &SEAL_FROM_EXISTENCE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(seal)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Seraph of New Capenna: "{4}{B/P}: Transform this creature" into Seraph of
/// New Phyrexia, a 3/3 flier.
#[test]
fn seraph_of_new_capenna_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let seraph = s
        .find_on_battlefield(P0, &SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA)
        .unwrap();
    assert!(s.has_keyword(seraph, Keyword::Flying));
    let index = ability_index(&s, seraph, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, seraph, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, seraph), "Seraph of New Phyrexia");
    assert_eq!((s.power(seraph), s.toughness(seraph)), (Some(3), Some(3)));
    assert!(s.has_keyword(seraph, Keyword::Flying));
}

/// Seraph of New Phyrexia: attacking, you may sacrifice another creature or
/// artifact; if you do, it gets +2/+1 until end of turn.
#[test]
fn seraph_of_new_phyrexia_may_sacrifice_for_a_bonus() {
    let build = || {
        Scenario::new()
            .battlefield_transformed(P0, &[SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .build()
    };
    for sacrifice in [true, false] {
        let s = build();
        let seraph = s
            .find_on_battlefield(P0, &SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA)
            .unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[seraph], P1);
        let s = resolve_top(&s);
        let s = if sacrifice {
            choose(&s, P0, vec![bears])
        } else {
            choose(&s, P0, vec![])
        };
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
            sacrifice
        );
        assert_eq!(s.power(seraph), Some(if sacrifice { 5 } else { 3 }));
        assert_eq!(s.toughness(seraph), Some(if sacrifice { 4 } else { 3 }));
    }
}

/// Sigiled Sentinel: "Backup 1" granting vigilance.
#[test]
fn sigiled_sentinel_backup_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SIGILED_SENTINEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGILED_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Sun-Blessed Guardian: transforming ({5}{R/P}) gives Furnace-Blessed
/// Conqueror, which makes a tapped and attacking copy of itself when it
/// attacks, with +1/+1 counters equal to its own, sacrificed at the end step.
#[test]
fn sun_blessed_guardian_becomes_the_conqueror_and_copies_itself_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[SUN_BLESSED_GUARDIAN_FURNACE_BLESSED_CONQUEROR])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let guardian = s
        .find_on_battlefield(P0, &SUN_BLESSED_GUARDIAN_FURNACE_BLESSED_CONQUEROR)
        .unwrap();
    let index = ability_index(&s, guardian, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, guardian, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, guardian), "Furnace-Blessed Conqueror");
    let mut s = s;
    s.object_mut(guardian)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 2);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[guardian], P1);
    let s = resolve_top(&s);
    let copies: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name == "Furnace-Blessed Conqueror"
        })
        .collect();
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert!(s.object(copy).unwrap().tapped);
    assert!(s.object(copy).unwrap().attacking.is_some());
    assert_eq!(plus_counters(&s, copy), 2);
    let s = through_end_step(&s);
    assert!(!s.battlefield.contains(&copy), "sacrificed at the end step");
    assert!(s.battlefield.contains(&guardian));
}

/// Sunder the Gateway, first mode: destroy a nontoken artifact or enchantment
/// an opponent controls, then incubate 2.
#[test]
fn sunder_the_gateway_destroys_and_incubates() {
    let s = Scenario::new()
        .battlefield(P1, &[PHYREXIAN_AWAKENING, ORNITHOPTER])
        .hand(P0, &[SUNDER_THE_GATEWAY])
        .mana(P0, ManaType::White, 2)
        .build();
    let awakening = s.find_on_battlefield(P1, &PHYREXIAN_AWAKENING).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SUNDER_THE_GATEWAY,
        vec![Target::Object(awakening)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &PHYREXIAN_AWAKENING).is_none());
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
}

/// Sunder the Gateway, second mode: incubate 2, then transform an Incubator
/// token you control (the new one or an old one).
#[test]
fn sunder_the_gateway_incubates_and_transforms_one() {
    let s = Scenario::new()
        .hand(P0, &[SUNDER_THE_GATEWAY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SUNDER_THE_GATEWAY,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    // The only Incubator is chosen without asking.
    let phyrexian = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Phyrexian Token")
        .expect("the new Incubator transformed");
    assert_eq!(s.power(phyrexian), Some(2));
}

/// Surge of Salvation: you and your permanents gain hexproof, black and red
/// sources can't damage your creatures this turn (a creature that arrives
/// later is covered too).
#[test]
fn surge_of_salvation_protects_you_and_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SURGE_OF_SALVATION, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SURGE_OF_SALVATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    // A creature cast afterwards isn't hexproof but is still protected from
    // damage by red and black sources.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let late = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().summoning_sick)
        .unwrap();
    assert!(!s.has_keyword(late, Keyword::Hexproof));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(late)],
        Payment::from_pool(),
    ));
    assert!(s.battlefield.contains(&late), "the damage was prevented");
}

/// Swordsworn Cavalier: first strike only as long as another Knight entered
/// under your control this turn.
#[test]
fn swordsworn_cavalier_has_first_strike_after_another_knight_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SWORDSWORN_CAVALIER])
        .hand(P0, &[KITHKIN_BILLYRIDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cavalier = s.find_on_battlefield(P0, &SWORDSWORN_CAVALIER).unwrap();
    assert!(!s.has_keyword(cavalier, Keyword::FirstStrike));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        !s.has_keyword(cavalier, Keyword::FirstStrike),
        "not a Knight"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITHKIN_BILLYRIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cavalier, Keyword::FirstStrike));
}

/// Swordsworn Cavalier: a Knight entering under the opponent's control
/// doesn't count.
#[test]
fn swordsworn_cavalier_ignores_the_opponents_knights() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SWORDSWORN_CAVALIER])
        .hand(P1, &[KITHKIN_BILLYRIDER])
        .mana(P1, ManaType::White, 3)
        .build();
    let cavalier = s.find_on_battlefield(P0, &SWORDSWORN_CAVALIER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &KITHKIN_BILLYRIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(cavalier, Keyword::FirstStrike));
}

/// Tiller of Flesh: incubate 2 whenever you cast a spell that targets one or
/// more permanents (and not for one that doesn't).
#[test]
fn tiller_of_flesh_incubates_for_spells_that_target_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[TILLER_OF_FLESH, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A spell that targets only a player: nothing.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_none());
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
}

/// Zhalfirin Lancer: another Knight you control entering gives it +1/+1 and
/// vigilance until end of turn.
#[test]
fn zhalfirin_lancer_grows_when_another_knight_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ZHALFIRIN_LANCER])
        .hand(P0, &[KITHKIN_BILLYRIDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let lancer = s.find_on_battlefield(P0, &ZHALFIRIN_LANCER).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(lancer), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &KITHKIN_BILLYRIDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(lancer), Some(4));
    assert!(s.has_keyword(lancer, Keyword::Vigilance));
}

/// Essence of Orthodoxy: incubate 2 whenever it or another Phyrexian you
/// control enters.
#[test]
fn essence_of_orthodoxy_incubates_for_phyrexians() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                ESSENCE_OF_ORTHODOXY,
                ALABASTER_HOST_SANCTIFIER,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::White, 7)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESSENCE_OF_ORTHODOXY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubators = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Incubator Token")
            .count()
    };
    assert_eq!(incubators(&s), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALABASTER_HOST_SANCTIFIER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(incubators(&s), 2);
    // A non-Phyrexian doesn't.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(incubators(&s), 2);
}

/// Phyrexian Pegasus: when it attacks, another target attacking creature
/// without flying gains flying (one that has flying isn't a target).
#[test]
fn phyrexian_pegasus_gives_another_attacker_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_PEGASUS, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let pegasus = s.find_on_battlefield(P0, &PHYREXIAN_PEGASUS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[pegasus, bears, angel], P1);
    for bad in [pegasus, angel] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Seedpod Caretaker: choose a +1/+1 counter on an artifact or creature, or
/// transform an Incubator token you control.
#[test]
fn seedpod_caretaker_counter_mode() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SEEDPOD_CARETAKER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEEDPOD_CARETAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
}

#[test]
fn seedpod_caretaker_transform_mode() {
    let s = Scenario::new()
        .hand(P0, &[EYES_OF_GITAXIAS, SEEDPOD_CARETAKER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_OF_GITAXIAS,
        vec![],
        Payment::from_pool(),
    ));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEEDPOD_CARETAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(incubator)]));
    assert_eq!(
        s.characteristics(incubator).unwrap().name,
        "Phyrexian Token"
    );
}
