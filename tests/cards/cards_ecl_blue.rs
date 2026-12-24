//! Behaviour tests for the blue Lorwyn Eclipsed (ECL) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Glen Elendra's Answer: every spell and ability an opponent controls is
/// countered, and you create a 1/1 blue and black flying Faerie for each.
#[test]
fn glen_elendras_answer_counters_everything_opponents_control() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::White, 3)
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[FIEND_HUNTER, LIGHTNING_BOLT])
        .hand(P0, &[GLEN_ELENDRAS_ANSWER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P1, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P1, vec![Target::Object(bear)]);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLEN_ELENDRAS_ANSWER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let faeries: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(faeries.len(), 2);
    let chars = s.characteristics(faeries[0]).unwrap();
    assert_eq!(chars.name, "Faerie Token");
    assert_eq!(chars.colors, vec![Color::Blue, Color::Black]);
    assert!(s.has_keyword(faeries[0], Keyword::Flying));
}

/// Glen Elendra's Answer can't be countered.
#[test]
fn glen_elendras_answer_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[GLEN_ELENDRAS_ANSWER])
        .mana(P0, ManaType::Blue, 4)
        .hand(P1, &[CANCEL])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &GLEN_ELENDRAS_ANSWER, vec![], Payment::from_pool());
    let answer = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(answer)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "still on the stack");
}

/// Mirrorform: each nonland permanent you control becomes a copy of the
/// target, indefinitely; lands don't.
#[test]
fn mirrorform_turns_each_nonland_permanent_you_control_into_a_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, CHROMATIC_SPHERE, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MIRRORFORM])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRRORFORM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 2);
    for id in [bear, sphere] {
        assert_eq!(s.characteristics(id).unwrap().name, "Serra Angel");
        assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    }
    assert_eq!(s.characteristics(island).unwrap().name, "Island");
}

/// Mirrorform can't target an Aura.
#[test]
fn mirrorform_cant_target_an_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SECRET_INVASION, P0, &BEAR_CUB)
        .hand(P0, &[MIRRORFORM])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let aura = s.find_on_battlefield(P0, &SECRET_INVASION).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MIRRORFORM,
            vec![Target::Object(aura)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Casts `card` from player 0's hand, paying with every untapped Island
/// they control, and resolves it.
fn cast_with_islands(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let islands: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &ISLAND)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .collect();
    resolve_top(&cast(s, P0, card, targets, Payment::tap(&islands)))
}

/// Whether choosing these targets for the pending trigger is refused.
fn targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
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

/// Aquitect's Defenses: "Flash"; "Enchant creature you control"; "When
/// this Aura enters, enchanted creature gains hexproof until end of turn.";
/// "Enchanted creature gets +1/+2."
#[test]
fn aquitects_defenses_gives_hexproof_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[AQUITECTS_DEFENSES])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(
        try_cast(
            &s,
            P0,
            &AQUITECTS_DEFENSES,
            vec![Target::Object(angel)],
            Payment::tap(&islands)
        )
        .is_err(),
        "enchant creature you control"
    );
    let s = cast_with_islands(&s, &AQUITECTS_DEFENSES, vec![Target::Object(cub)]);
    assert_eq!(s.stack.len(), 1, "its enter trigger");
    let s = resolve_top(&s);
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(4)));
}

/// Blossombind: "When this Aura enters, tap enchanted creature.";
/// "Enchanted creature can't become untapped and can't have counters put
/// on it."
#[test]
fn blossombind_taps_and_locks_the_creature() {
    let untap_and_grow = CardDefinition::instant(
        OracleId::new("test-untap-and-grow"),
        "Test Untap and Grow",
        "{0}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BLOSSOMBIND])
        .card_in_hand(P0, untap_and_grow)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_with_islands(
        &s,
        &BLOSSOMBIND,
        vec![Target::Object(angel)],
    ));
    assert!(s.object(angel).unwrap().tapped);
    let spell = s.find_in_hand_named(P0, "Test Untap and Grow").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped, "can't become untapped");
    assert_eq!(s.power(angel), Some(4), "can't have counters put on it");
}

/// Champions of the Shoal: "As an additional cost to cast this spell,
/// behold a Merfolk and exile it."; "Whenever this creature enters ..., tap
/// up to one target creature and put a stun counter on it."; "When this
/// creature leaves the battlefield, return the exiled card to its owner's
/// hand."
#[test]
fn champions_of_the_shoal_beholds_a_merfolk_and_stuns_as_it_enters() {
    let wrath = CardDefinition::sorcery(OracleId::new("test-wrath-shoal"), "Test Wrath", "{0}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().named("Champions of the Shoal"),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CHAMPIONS_OF_THE_SHOAL, ADEPT_WATERSHAPER])
        .card_in_hand(P0, wrath)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let merfolk = s.find_in_hand(P0, &ADEPT_WATERSHAPER).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(
        try_cast(
            &s,
            P0,
            &CHAMPIONS_OF_THE_SHOAL,
            vec![],
            Payment::tap(&islands)
        )
        .is_err(),
        "nothing beheld"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Behold(merfolk)],
        ..Payment::tap(&islands)
    };
    let s = resolve_top(&cast(&s, P0, &CHAMPIONS_OF_THE_SHOAL, vec![], payment));
    assert!(s.find_in_hand(P0, &ADEPT_WATERSHAPER).is_none(), "exiled");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let angel_now = s.object(angel).unwrap();
    assert!(angel_now.tapped);
    assert_eq!(angel_now.counter(&CounterKind::Named("stun".into())), 1);

    let wrath = s.find_in_hand_named(P0, "Test Wrath").unwrap();
    let s = resolve_top(&cast_from(&s, P0, wrath, vec![], Payment::default()).unwrap());
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand(P0, &ADEPT_WATERSHAPER).is_some(),
        "the exiled card returns"
    );
}

/// Champions of the Shoal: "Whenever this creature ... becomes tapped, tap
/// up to one target creature and put a stun counter on it."
#[test]
fn champions_of_the_shoal_stuns_when_it_becomes_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHAMPIONS_OF_THE_SHOAL])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let champions = s.find_on_battlefield(P0, &CHAMPIONS_OF_THE_SHOAL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[champions], P1);
    // Up to one: none is fine.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(!none.object(angel).unwrap().tapped && !none.object(cub).unwrap().tapped);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
}

/// Disruptor of Currents: "Flash"; "Convoke"; "When this creature enters,
/// return up to one other target nonland permanent to its owner's hand."
#[test]
fn disruptor_of_currents_bounces_another_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .hand(P0, &[DISRUPTOR_OF_CURRENTS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    // Convoke: the Bear Cub pays {1}.
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub])],
        ..Payment::tap(&islands)
    };
    let s = resolve_top(&cast(&s, P0, &DISRUPTOR_OF_CURRENTS, vec![], payment));
    let disruptor = s.find_on_battlefield(P0, &DISRUPTOR_OF_CURRENTS).unwrap();
    assert!(s.has_keyword(disruptor, Keyword::Flash));
    assert!(s.object(cub).unwrap().tapped);
    assert!(targets_refused(&s, vec![Target::Object(plains)]), "nonland");
    assert!(
        targets_refused(&s, vec![Target::Object(disruptor)]),
        "other"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// Flitterwing Nuisance: "Flying"; "This creature enters with a -1/-1
/// counter on it."
#[test]
fn flitterwing_nuisance_enters_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[FLITTERWING_NUISANCE])
        .build();
    let s = cast_with_islands(&s, &FLITTERWING_NUISANCE, vec![]);
    let nuisance = s.find_on_battlefield(P0, &FLITTERWING_NUISANCE).unwrap();
    assert!(s.has_keyword(nuisance, Keyword::Flying));
    assert_eq!(
        (s.power(nuisance), s.toughness(nuisance)),
        (Some(1), Some(1))
    );
}

/// Flitterwing Nuisance: "{2}{U}, Remove a counter from this creature:
/// Whenever a creature you control deals combat damage to a player or
/// planeswalker this turn, draw a card."
#[test]
fn flitterwing_nuisance_draws_for_combat_damage_this_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, FLITTERWING_NUISANCE, BEAR_CUB],
        )
        .counters(P0, &FLITTERWING_NUISANCE, CounterKind::MinusOneMinusOne, 1)
        .library(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let nuisance = s.find_on_battlefield(P0, &FLITTERWING_NUISANCE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, nuisance, "draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            nuisance,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::tap(&islands)
    };
    let s = resolve_top(&activate(&s, P0, nuisance, index, vec![], payment).unwrap());
    assert_eq!(s.power(nuisance), Some(2), "the counter was removed");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // The Bear Cub attacks the planeswalker, the Nuisance the player: each
    // one's combat damage draws a card.
    let ajani = s
        .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let attackers = vec![
        AttackDeclaration {
            attacker: cub,
            target: AttackTarget::Planeswalker(ajani),
        },
        AttackDeclaration {
            attacker: nuisance,
            target: AttackTarget::Player(P1),
        },
    ];
    let s = apply(
        &s,
        GameAction::declare_attackers(P0, attackers).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| s.stack.len() == 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

/// Glamer Gifter: "Flash"; "Flying"; "When this creature enters, choose up
/// to one other target creature. Until end of turn, that creature has base
/// power and toughness 4/4 and gains all creature types."
#[test]
fn glamer_gifter_makes_another_creature_a_4_4_of_every_type() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, BEAR_CUB])
        .hand(P0, &[GLAMER_GIFTER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_with_islands(&s, &GLAMER_GIFTER, vec![]);
    let gifter = s.find_on_battlefield(P0, &GLAMER_GIFTER).unwrap();
    assert!(s.has_keyword(gifter, Keyword::Flash) && s.has_keyword(gifter, Keyword::Flying));
    assert!(targets_refused(&s, vec![Target::Object(gifter)]), "other");
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.power(cub), Some(2), "up to one: none chosen");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    let cub_now = s.characteristics(cub).unwrap();
    assert!(cub_now.has_subtype("Kithkin") && cub_now.has_subtype("Merfolk"));
}

/// Glamermite: "Flash"; "Flying"; "When this creature enters, choose one —
/// • Tap target creature. • Untap target creature."
#[test]
fn glamermite_taps_or_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GLAMERMITE])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_with_islands(&s, &GLAMERMITE, vec![]);
    let mite = s.find_on_battlefield(P0, &GLAMERMITE).unwrap();
    assert!(s.has_keyword(mite, Keyword::Flash) && s.has_keyword(mite, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));

    let tap = option(&s, P0, 0);
    let tap = resolve_top(&choose_targets(&tap, P0, vec![Target::Object(angel)]));
    assert!(tap.object(angel).unwrap().tapped);

    let untap = option(&s, P0, 1);
    let untap = resolve_top(&choose_targets(&untap, P0, vec![Target::Object(cub)]));
    assert!(!untap.object(cub).unwrap().tapped);
}

/// Glen Elendra Guardian: "Flash"; "Flying"; "This creature enters with a
/// -1/-1 counter on it."
#[test]
fn glen_elendra_guardian_enters_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[GLEN_ELENDRA_GUARDIAN])
        .build();
    let s = cast_with_islands(&s, &GLEN_ELENDRA_GUARDIAN, vec![]);
    let guardian = s.find_on_battlefield(P0, &GLEN_ELENDRA_GUARDIAN).unwrap();
    assert!(s.has_keyword(guardian, Keyword::Flash) && s.has_keyword(guardian, Keyword::Flying));
    assert_eq!(
        (s.power(guardian), s.toughness(guardian)),
        (Some(2), Some(3))
    );
}

/// Glen Elendra Guardian: "{1}{U}, Remove a counter from this creature:
/// Counter target noncreature spell. Its controller draws a card."
#[test]
fn glen_elendra_guardian_counters_a_noncreature_spell_and_its_controller_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, &[FOREST])
        .battlefield(P0, &[ISLAND, ISLAND, GLEN_ELENDRA_GUARDIAN])
        .counters(P0, &GLEN_ELENDRA_GUARDIAN, CounterKind::MinusOneMinusOne, 1)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let guardian = s.find_on_battlefield(P0, &GLEN_ELENDRA_GUARDIAN).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let bolt = spell_at(&s, 0);
    let index = ability_index(&s, guardian, "Counter target");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            guardian,
            CounterKind::MinusOneMinusOne,
            1,
        )])],
        ..Payment::tap(&islands)
    };
    let s = resolve_top(
        &activate(&s, P0, guardian, index, vec![Target::Object(bolt)], payment).unwrap(),
    );
    assert!(s.stack.is_empty(), "the Bolt was countered");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some(), "its controller drew");
    assert_eq!(s.power(guardian), Some(3));
}

/// Gravelgill Scoundrel: "Vigilance"; "Whenever this creature attacks, you
/// may tap another untapped creature you control. If you do, this creature
/// can't be blocked this turn."
#[test]
fn gravelgill_scoundrel_taps_another_creature_to_be_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRAVELGILL_SCOUNDREL, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let scoundrel = s.find_on_battlefield(P0, &GRAVELGILL_SCOUNDREL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack(&s, P0, &[scoundrel], P1));
    assert!(!s.object(scoundrel).unwrap().tapped, "vigilance");
    let to_blocks = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        })
    };
    let block = |s: &GameState| {
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: scoundrel,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };

    let declined = option(&s, P0, 0);
    assert!(!declined.object(cub).unwrap().tapped);
    assert!(block(&to_blocks(&declined)).is_ok());

    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![cub])
    } else {
        s
    };
    assert!(s.object(cub).unwrap().tapped);
    assert!(block(&to_blocks(&s)).is_err(), "can't be blocked");
}

/// Harmonized Crescendo: "Convoke"; "Choose a creature type. Draw a card
/// for each permanent you control of that type."
#[test]
fn harmonized_crescendo_draws_for_each_permanent_of_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[FLITTERWING_NUISANCE, GLEN_ELENDRA_GUARDIAN, BEAR_CUB])
        .battlefield(P1, &[FLITTERWING_NUISANCE])
        .hand(P0, &[HARMONIZED_CRESCENDO])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Convoke: the Bear Cub pays {1}.
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &HARMONIZED_CRESCENDO, vec![], payment));
    assert!(s.object(cub).unwrap().tapped);
    let s = name(&s, P0, "Faerie");
    assert_eq!(s.player(P0).hand.len(), 2, "two Faeries you control");
}

/// Illusion Spinners: "You may cast this spell as though it had flash if
/// you control a Faerie."
#[test]
fn illusion_spinners_has_flash_only_with_a_faerie() {
    let position = |faerie: bool| {
        let sc = Scenario::new()
            .active_player(P1)
            .hand(P0, &[ILLUSION_SPINNERS])
            .mana(P0, ManaType::Blue, 5);
        let sc = if faerie {
            sc.battlefield(P0, &[FLITTERWING_NUISANCE])
        } else {
            sc.battlefield(P0, &[BEAR_CUB])
        };
        apply(&sc.build(), GameAction::pass(P1), &ApplyFlags::NONE).unwrap()
    };
    let without = position(false);
    assert!(
        try_cast(
            &without,
            P0,
            &ILLUSION_SPINNERS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let with = position(true);
    let s = resolve_top(&cast(
        &with,
        P0,
        &ILLUSION_SPINNERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ILLUSION_SPINNERS).is_some());
}

/// Illusion Spinners: "Flying"; "This creature has hexproof as long as it's
/// untapped."
#[test]
fn illusion_spinners_has_hexproof_while_untapped() {
    let untapped = Scenario::new()
        .battlefield(P0, &[ILLUSION_SPINNERS])
        .build();
    let spinners = untapped
        .find_on_battlefield(P0, &ILLUSION_SPINNERS)
        .unwrap();
    assert!(untapped.has_keyword(spinners, Keyword::Flying));
    assert!(untapped.has_keyword(spinners, Keyword::Hexproof));
    let tapped = Scenario::new()
        .battlefield_tapped(P0, &[ILLUSION_SPINNERS])
        .build();
    let spinners = tapped.find_on_battlefield(P0, &ILLUSION_SPINNERS).unwrap();
    assert!(!tapped.has_keyword(spinners, Keyword::Hexproof));
}

/// Kulrath Mystic: "Whenever you cast a spell with mana value 4 or greater,
/// this creature gets +2/+0 and gains vigilance until end of turn."
#[test]
fn kulrath_mystic_grows_on_big_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KULRATH_MYSTIC])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mystic = s.find_on_battlefield(P0, &KULRATH_MYSTIC).unwrap();
    let small = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1, "mana value 2: no trigger");
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!((s.power(mystic), s.toughness(mystic)), (Some(4), Some(4)));
    assert!(s.has_keyword(mystic, Keyword::Vigilance));
}

/// Loch Mare: "This creature enters with three -1/-1 counters on it."
#[test]
fn loch_mare_enters_with_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[LOCH_MARE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &LOCH_MARE, vec![], Payment::from_pool()));
    let mare = s.find_on_battlefield(P0, &LOCH_MARE).unwrap();
    assert_eq!((s.power(mare), s.toughness(mare)), (Some(1), Some(2)));
}

/// Loch Mare: "{1}{U}, Remove a counter from this creature: Draw a card.";
/// "{2}{U}, Remove two counters from this creature: Tap target creature.
/// Put a stun counter on it."
#[test]
fn loch_mare_removes_counters_to_draw_or_stun() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCH_MARE])
        .counters(P0, &LOCH_MARE, CounterKind::MinusOneMinusOne, 3)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[FOREST])
        .build();
    let mare = s.find_on_battlefield(P0, &LOCH_MARE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let remove = |n| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            mare,
            CounterKind::MinusOneMinusOne,
            n,
        )])],
        ..Payment::from_pool()
    };
    let draw = ability_index(&s, mare, "Draw a card");
    let s = resolve_top(&activate(&s, P0, mare, draw, vec![], remove(1)).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(mare), Some(2));
    let stun = ability_index(&s, mare, "Tap target creature");
    let s =
        resolve_top(&activate(&s, P0, mare, stun, vec![Target::Object(angel)], remove(2)).unwrap());
    assert_eq!((s.power(mare), s.toughness(mare)), (Some(4), Some(5)));
    let angel = s.object(angel).unwrap();
    assert!(angel.tapped);
    assert_eq!(angel.counter(&CounterKind::Named("stun".into())), 1);
}

/// Lofty Dreams: "Convoke"; "Enchant creature"; "When this Aura enters,
/// draw a card."; "Enchanted creature gets +2/+2 and has flying."
#[test]
fn lofty_dreams_draws_and_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LOFTY_DREAMS])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOFTY_DREAMS,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Noggle the Mind: "Flash"; "Enchant creature"; "Enchanted creature loses
/// all abilities and is a colorless Noggle with base power and toughness
/// 1/1."
#[test]
fn noggle_the_mind_makes_a_colorless_1_1_noggle() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, THREE_TREE_MASCOT])
        .hand(P0, &[NOGGLE_THE_MIND, NOGGLE_THE_MIND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mascot = s.find_on_battlefield(P1, &THREE_TREE_MASCOT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOGGLE_THE_MIND,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOGGLE_THE_MIND,
        vec![Target::Object(mascot)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let c = s.characteristics(angel).unwrap();
    assert!(c.colors.is_empty());
    assert_eq!(c.subtypes, vec!["Noggle".to_string()]);
    // A changeling loses every other creature type and its abilities.
    let c = s.characteristics(mascot).unwrap();
    assert!(c.has_subtype("Noggle") && !c.has_subtype("Elf"));
    assert!(s.abilities_of(mascot).is_empty());
}

/// Oko, Lorwyn Liege +2: "Up to one target creature gains all creature
/// types. (This effect doesn't end.)"
#[test]
fn oko_plus_two_gives_all_creature_types_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let oko = s
        .find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
        .unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plus = ability_index(&s, oko, "+2:");
    let none = resolve_top(&activate(&s, P0, oko, plus, vec![], Payment::default()).unwrap());
    assert_eq!(none.object(oko).unwrap().counter(&CounterKind::Loyalty), 5);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oko,
            plus,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    let c = s.characteristics(cub).unwrap();
    assert!(c.has_subtype("Merfolk") && c.has_subtype("Bear"));
}

/// Oko, Lorwyn Liege +1: "Target creature gets -2/-0 until your next turn."
#[test]
fn oko_plus_one_shrinks_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let oko = s
        .find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plus = ability_index(&s, oko, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            oko,
            plus,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(4)));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.power(angel), Some(2), "still during the opponent's turn");
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(s.power(angel), Some(4));
}

/// Oko: "At the beginning of your first main phase, you may pay {G}. If you
/// do, transform Oko." (and {U} back).
#[test]
fn oko_transforms_when_you_pay() {
    let position = |transformed: bool| {
        let sc = Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[FOREST, ISLAND])
            .library(P0, &[FOREST])
            .library(P1, &[FOREST]);
        if transformed {
            sc.battlefield_transformed(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
        } else {
            sc.battlefield(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
        }
        .build()
    };
    for (transformed, land, after) in [
        (false, FOREST, "Oko, Shadowmoor Scion"),
        (true, ISLAND, "Oko, Lorwyn Liege"),
    ] {
        let s = position(transformed);
        let oko = s
            .find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
            .unwrap();
        let land = s.find_on_battlefield(P0, &land).unwrap();
        let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
        let declined = pay(&s, P0, None);
        assert_ne!(face_name(&declined, oko), after);
        let s = pay(&s, P0, Some(Payment::tap(&[land])));
        assert_eq!(face_name(&s, oko), after);
    }
}

/// Oko, Shadowmoor Scion −1: "Mill three cards. You may put a permanent
/// card from among them into your hand."
#[test]
fn oko_minus_one_mills_and_takes_a_permanent_card() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[LIGHTNING_BOLT, SERRA_ANGEL, FOREST, ISLAND])
        .build();
    let oko = s
        .find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
        .unwrap();
    let minus = ability_index(&s, oko, "−1:");
    let s = resolve_top(&activate(&s, P0, oko, minus, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let refused = |card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(&LIGHTNING_BOLT), "not a permanent card");
    assert!(refused(&BEAR_CUB), "not milled this way");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Oko, Shadowmoor Scion −3: "Create two 3/3 green Elk creature tokens."
#[test]
fn oko_minus_three_creates_two_elk() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
        .build();
    let oko = s
        .find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
        .unwrap();
    let minus = ability_index(&s, oko, "−3:");
    let s = resolve_top(&activate(&s, P0, oko, minus, vec![], Payment::default()).unwrap());
    let elk: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Elk Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(elk.len(), 2);
    assert_eq!((s.power(elk[0]), s.toughness(elk[0])), (Some(3), Some(3)));
}

/// Oko, Shadowmoor Scion −6: "Choose a creature type. You get an emblem
/// with "Creatures you control of the chosen type get +3/+3 and have
/// vigilance and hexproof.""
///
/// At exactly six loyalty Oko dies paying the cost; the emblem still gets
/// the type chosen as the ability resolves (rule 607.2d).
#[test]
fn oko_minus_six_emblem_pumps_the_chosen_type() {
    for extra in [3, 4] {
        let s = Scenario::new()
            .battlefield_transformed(P0, &[OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION])
            .counters(
                P0,
                &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION,
                CounterKind::Loyalty,
                extra,
            )
            .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
            .battlefield(P1, &[BEAR_CUB])
            .build();
        let oko = s
            .find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
            .unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let minus = ability_index(&s, oko, "−6:");
        let s = resolve_top(&activate(&s, P0, oko, minus, vec![], Payment::default()).unwrap());
        let s = name(&s, P0, "Bear");
        assert_eq!(
            s.find_on_battlefield(P0, &OKO_LORWYN_LIEGE_OKO_SHADOWMOOR_SCION)
                .is_some(),
            extra == 4
        );
        assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
        assert!(s.has_keyword(cub, Keyword::Vigilance) && s.has_keyword(cub, Keyword::Hexproof));
        assert_eq!(s.power(theirs), Some(2), "only creatures you control");
        assert_eq!(s.power(angel), Some(4), "only the chosen type");
        assert!(!s.has_keyword(angel, Keyword::Hexproof));
    }
}

/// Omni-Changeling: "Changeling"; "Convoke"; "You may have this creature
/// enter as a copy of any creature on the battlefield, except it has
/// changeling."
#[test]
fn omni_changeling_enters_as_a_copy_with_changeling() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[OMNI_CHANGELING])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMNI_CHANGELING,
        vec![],
        Payment::from_pool(),
    ));
    let declined = choose(&s, P0, vec![]);
    let changeling = declined.find_on_battlefield(P0, &OMNI_CHANGELING);
    assert!(changeling.is_none(), "a 0/0 without a copy dies");
    let s = choose(&s, P0, vec![angel]);
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Serra Angel")
        .map(|o| o.id)
        .expect("entered as a copy");
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
    assert!(s.has_keyword(copy, Keyword::Flying));
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_subtype("Angel") && c.has_subtype("Merfolk"));
}

/// Pestered Wellguard: "Whenever this creature becomes tapped, create a 1/1
/// blue and black Faerie creature token with flying."
#[test]
fn pestered_wellguard_makes_a_faerie_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PESTERED_WELLGUARD])
        .build();
    let wellguard = s.find_on_battlefield(P0, &PESTERED_WELLGUARD).unwrap();
    let s = resolve_top(&attack(&s, P0, &[wellguard], P1));
    let faerie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    let c = s.characteristics(faerie).unwrap();
    assert_eq!(c.colors, vec![Color::Blue, Color::Black]);
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

/// Rime Chill: "Vivid — This spell costs {1} less to cast for each color
/// among permanents you control."; "Tap up to two target creatures. Put a
/// stun counter on each of them."; "Draw a card."
#[test]
fn rime_chill_costs_less_with_colors_and_stuns_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FLITTERWING_NUISANCE, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[RIME_CHILL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Green, blue and white: {6}{U} costs {3}{U}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIME_CHILL,
        vec![Target::Object(angel), Target::Object(cub)],
        Payment::from_pool(),
    ));
    for id in [angel, cub] {
        let o = s.object(id).unwrap();
        assert!(o.tapped);
        assert_eq!(o.counter(&CounterKind::Named("stun".into())), 1);
    }
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rime Chill costs full price with no colored permanents.
#[test]
fn rime_chill_costs_full_without_colors() {
    let s = Scenario::new()
        .hand(P0, &[RIME_CHILL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    assert!(try_cast(&s, P0, &RIME_CHILL, vec![], Payment::from_pool()).is_err());
}

/// Rimefire Torque: "As this artifact enters, choose a creature type.";
/// "Whenever a permanent you control of the chosen type enters, put a
/// charge counter on this artifact."
#[test]
fn rimefire_torque_charges_on_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[RIMEFIRE_TORQUE, BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIMEFIRE_TORQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    let torque = s.find_on_battlefield(P0, &RIMEFIRE_TORQUE).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a Cat: no trigger");
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        s.object(torque)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        1
    );
}

/// Rimefire Torque: "{T}, Remove three charge counters from this artifact:
/// When you next cast an instant or sorcery spell this turn, copy it."
#[test]
fn rimefire_torque_copies_the_next_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[RIMEFIRE_TORQUE])
        .counters(P0, &RIMEFIRE_TORQUE, CounterKind::Named("charge".into()), 3)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let torque = s.find_on_battlefield(P0, &RIMEFIRE_TORQUE).unwrap();
    let index = ability_index(&s, torque, "copy it");
    let s = resolve_top(&activate(&s, P0, torque, index, vec![], Payment::default()).unwrap());
    let o = s.object(torque).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("charge".into())), 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The delayed trigger copies it; the copy may get new targets.
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 14);
}

/// Rimekin Recluse: "When this creature enters, return up to one other
/// target creature to its owner's hand."
#[test]
fn rimekin_recluse_bounces_another_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RIMEKIN_RECLUSE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIMEKIN_RECLUSE,
        vec![],
        Payment::from_pool(),
    ));
    let recluse = s.find_on_battlefield(P0, &RIMEKIN_RECLUSE).unwrap();
    assert!(targets_refused(&s, vec![Target::Object(recluse)]), "other");
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// Shinestriker: "Flying"; "Vivid — When this creature enters, draw cards
/// equal to the number of colors among permanents you control."
#[test]
fn shinestriker_draws_for_each_color() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[SHINESTRIKER])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHINESTRIKER,
        vec![],
        Payment::from_pool(),
    )));
    let striker = s.find_on_battlefield(P0, &SHINESTRIKER).unwrap();
    assert!(s.has_keyword(striker, Keyword::Flying));
    // Green, white and (Shinestriker itself) blue.
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Silvergill Mentor: "As an additional cost to cast this spell, behold a
/// Merfolk or pay {2}."; "When this creature enters, create a 1/1 white and
/// blue Merfolk creature token."
#[test]
fn silvergill_mentor_beholds_or_pays_and_makes_a_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SILVERGILL_MENTOR, ADEPT_WATERSHAPER])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let merfolk = s.find_in_hand(P0, &ADEPT_WATERSHAPER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SILVERGILL_MENTOR,
            vec![],
            Payment::tap(&islands[..2])
        )
        .is_err(),
        "neither beheld nor paid"
    );
    let beheld = Payment {
        additional: vec![AdditionalCost::Behold(merfolk)],
        ..Payment::tap(&islands[..2])
    };
    let s1 = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SILVERGILL_MENTOR,
        vec![],
        beheld,
    )));
    let s2 = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SILVERGILL_MENTOR,
        vec![],
        Payment::tap(&islands),
    )));
    for s in [s1, s2] {
        let token = s
            .permanents()
            .find(|o| o.controller == P0 && o.card.is_token)
            .map(|o| o.id)
            .expect("a Merfolk token");
        let c = s.characteristics(token).unwrap();
        assert_eq!(c.name, "Merfolk Token");
        assert_eq!(c.colors, vec![Color::White, Color::Blue]);
    }
}

/// Silvergill Peddler: "Whenever this creature becomes tapped, draw a card,
/// then discard a card."
#[test]
fn silvergill_peddler_loots_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SILVERGILL_PEDDLER])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let peddler = s.find_on_battlefield(P0, &SILVERGILL_PEDDLER).unwrap();
    let s = resolve_top(&attack(&s, P0, &[peddler], P1));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew");
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Spell Snare: "Counter target spell with mana value 2."
#[test]
fn spell_snare_counters_only_mana_value_two() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[SPELL_SNARE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let cub = spell_at(&s, 0);
    let bolt = spell_at(&s, 1);
    assert!(
        try_cast(
            &s,
            P0,
            &SPELL_SNARE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 1"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELL_SNARE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Stratosoarer: "Flying"; "When this creature enters, target creature
/// gains flying until end of turn."
#[test]
fn stratosoarer_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[STRATOSOARER])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &STRATOSOARER, vec![], Payment::from_pool()));
    let soarer = s.find_on_battlefield(P0, &STRATOSOARER).unwrap();
    assert!(s.has_keyword(soarer, Keyword::Flying));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Stratosoarer: "Basic landcycling {1}{U}".
#[test]
fn stratosoarer_basic_landcycling() {
    let s = Scenario::new()
        .hand(P0, &[STRATOSOARER])
        .library(P0, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let soarer = s.find_in_hand(P0, &STRATOSOARER).unwrap();
    let i = s
        .abilities_of(soarer)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, soarer, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &STRATOSOARER).is_some());
    let island = s.player(P0).library[1];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Summit Sentinel: "When this creature dies, draw a card."
#[test]
fn summit_sentinel_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMIT_SENTINEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sentinel = s.find_on_battlefield(P0, &SUMMIT_SENTINEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sentinel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SUMMIT_SENTINEL).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sunderflock: "This spell costs {X} less to cast, where X is the greatest
/// mana value among Elementals you control."; "Flying"; "When this creature
/// enters, if you cast it, return all non-Elemental creatures to their
/// owners' hands."
#[test]
fn sunderflock_costs_less_and_bounces_non_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[SHINESTRIKER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SUNDERFLOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    // Shinestriker's mana value 6: {7}{U}{U} costs {1}{U}{U}.
    let s = resolve_top(&cast(&s, P0, &SUNDERFLOCK, vec![], Payment::from_pool()));
    let flock = s.find_on_battlefield(P0, &SUNDERFLOCK).unwrap();
    assert!(s.has_keyword(flock, Keyword::Flying));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &SHINESTRIKER).is_some());
    assert!(s.find_on_battlefield(P0, &SUNDERFLOCK).is_some());
}

/// Sunderflock: "if you cast it": put onto the battlefield otherwise, it
/// doesn't trigger.
#[test]
fn sunderflock_doesnt_bounce_if_not_cast() {
    let cheat = CardDefinition::sorcery(OracleId::new("test-cheat-flock"), "Test Cheat", "{0}")
        .spell(
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(ObjectFilter::card_in_hand().named("Sunderflock")),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        );
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SUNDERFLOCK])
        .card_in_hand(P0, cheat)
        .build();
    let cheat = s.find_in_hand_named(P0, "Test Cheat").unwrap();
    let s = resolve_top(&cast_from(&s, P0, cheat, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &SUNDERFLOCK).is_some());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Swat Away: "The owner of target spell or creature puts it on their
/// choice of the top or bottom of their library": a spell leaves the
/// stack, so it never resolves.
#[test]
fn swat_away_puts_a_spell_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, SWAT_AWAY])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    let mtg_engine::stack::StackSource::Spell(bolt) = s.stack[0].source else {
        panic!("expected the bolt on the stack");
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWAT_AWAY,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.stack.is_empty(), "the bolt left the stack");
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.player(P1).life, 20);
}

/// Swat Away: "This spell costs {2} less to cast if a creature is
/// attacking you."; an attacking creature goes to the bottom of its
/// owner's library.
#[test]
fn swat_away_costs_two_less_while_a_creature_attacks_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, FOREST])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[SWAT_AWAY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(
        try_cast(
            &s,
            P0,
            &SWAT_AWAY,
            vec![Target::Object(angel)],
            Payment::tap(&islands)
        )
        .is_err(),
        "full cost with nothing attacking"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[angel], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWAT_AWAY,
        vec![Target::Object(angel)],
        Payment::tap(&islands),
    ));
    let s = option(&s, P1, 1);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let lib = &s.player(P1).library;
    assert_eq!(s.object(lib[2]).unwrap().card.name, "Serra Angel");
}

const SYGG: OracleId = SYGG_WANDERWINE_WISDOM_SYGG_WANDERBRINE_SHIELD;

/// Sygg, Wanderwine Wisdom: "Sygg can't be blocked."; "Whenever this
/// creature enters or transforms into Sygg, Wanderwine Wisdom, target
/// creature gains "Whenever this creature deals combat damage to a player
/// or planeswalker, draw a card" until end of turn."
#[test]
fn sygg_grants_a_combat_damage_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SYGG])
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST, FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &SYGG, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the Bear Cub draws");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL) == Some(angel));
}

/// Sygg: "Sygg can't be blocked." (both faces)
#[test]
fn sygg_cant_be_blocked() {
    for transformed in [false, true] {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[SERRA_ANGEL]);
        let s = if transformed {
            sc.battlefield_transformed(P0, &[SYGG])
        } else {
            sc.battlefield(P0, &[SYGG])
        }
        .build();
        let sygg = s.find_on_battlefield(P0, &SYGG).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = attack(&s, P0, &[sygg], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: angel,
                        attacker: sygg,
                    }],
                )
                .build(),
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
}

/// Sygg: "At the beginning of your first main phase, you may pay {W}. If
/// you do, transform Sygg."; Sygg, Wanderbrine Shield: "Whenever this
/// creature transforms into Sygg, Wanderbrine Shield, target creature you
/// control gains protection from each color until your next turn."
#[test]
fn sygg_transforms_and_protects_a_creature() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[SYGG, PLAINS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let sygg = s.find_on_battlefield(P0, &SYGG).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let declined = pay(&s, P0, None);
    assert_eq!(face_name(&declined, sygg), "Sygg, Wanderwine Wisdom");
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    assert_eq!(face_name(&s, sygg), "Sygg, Wanderbrine Shield");
    assert!(
        targets_refused(&s, vec![Target::Object(angel)]),
        "you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    // Still protected during the opponent's turn: a red spell can't target
    // it.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(cub)],
            Payment::tap(&[mountain])
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain])
        )
        .is_ok()
    );
}

/// Tanufel Rimespeaker: "Whenever you cast a spell with mana value 4 or
/// greater, draw a card."
#[test]
fn tanufel_rimespeaker_draws_on_big_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[TANUFEL_RIMESPEAKER])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let small = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1, "mana value 2: no trigger");
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Temporal Cleansing: "Convoke"; "The owner of target nonland permanent
/// puts it into their library second from the top or on the bottom."
#[test]
fn temporal_cleansing_tucks_second_from_top_or_bottom() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, PLAINS])
        .library(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[TEMPORAL_CLEANSING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TEMPORAL_CLEANSING,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMPORAL_CLEANSING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let second = option(&s, P1, 0);
    let library = &second.player(P1).library;
    assert_eq!(second.object(library[1]).unwrap().card.name, "Serra Angel");
    let bottom = option(&s, P1, 1);
    let library = &bottom.player(P1).library;
    assert_eq!(bottom.object(library[3]).unwrap().card.name, "Serra Angel");
}

/// Thirst for Identity: "Draw three cards. Then discard two cards unless
/// you discard a creature card."
#[test]
fn thirst_for_identity_discards_a_creature_or_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[THIRST_FOR_IDENTITY])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIRST_FOR_IDENTITY,
        vec![],
        Payment::from_pool(),
    ));
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let creature = choose(&s, P0, vec![cub]);
    assert_eq!(creature.player(P0).hand.len(), 2);
    assert!(creature.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = choose(&s, P0, vec![]);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Unexpected Assistance: "Convoke"; "Draw three cards, then discard a
/// card."
#[test]
fn unexpected_assistance_draws_three_and_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[UNEXPECTED_ASSISTANCE])
        .library(P0, &[BEAR_CUB, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNEXPECTED_ASSISTANCE,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Unwelcome Sprite: "Whenever you cast a spell during an opponent's turn,
/// surveil 2." A spell on your own turn doesn't trigger it.
#[test]
fn unwelcome_sprite_surveils_for_a_spell_on_an_opponents_turn() {
    let own_turn = Scenario::new()
        .battlefield(P0, &[UNWELCOME_SPRITE])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let own_turn = cast(&own_turn, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(own_turn.stack.len(), 1, "no trigger on your own turn");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[UNWELCOME_SPRITE])
        .hand(P0, &[OPT])
        .library(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the surveil trigger");
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a surveil, got {other:?}"),
    }
    let cub = s.player(P0).library[0];
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Savannah Lions"
    );
}

/// Wanderwine Distracter: "Whenever this creature becomes tapped, target
/// creature an opponent controls gets -3/-0 until end of turn."
#[test]
fn wanderwine_distracter_weakens_an_opposing_creature_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WANDERWINE_DISTRACTER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let distracter = s.find_on_battlefield(P0, &WANDERWINE_DISTRACTER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[distracter], P1);
    assert!(
        targets_refused(&s, vec![Target::Object(cub)]),
        "only an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(4));
}

/// The Merfolk tokens Wanderwine Farewell made for player 0.
fn wanderwine_farewell_merfolk_tokens(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Merfolk Token")
        .count()
}

/// Wanderwine Farewell: "Convoke"; "Return one or two target nonland
/// permanents to their owners' hands. Then if you control a Merfolk,
/// create a 1/1 white and blue Merfolk creature token for each permanent
/// returned to its owner's hand this way."
#[test]
fn wanderwine_farewell_bounces_and_makes_merfolk_if_you_control_one() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_BRANCHWALKER])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, PLAINS])
        .hand(P0, &[WANDERWINE_FAREWELL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let merfolk = s.find_on_battlefield(P0, &MERFOLK_BRANCHWALKER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WANDERWINE_FAREWELL,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "not a land"
    );
    // Convoke: the tapped Merfolk pays for {1}.
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![merfolk])],
        ..Payment::from_pool()
    };
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &WANDERWINE_FAREWELL,
        vec![Target::Object(angel), Target::Object(cub)],
        convoked,
    ));
    assert!(s2.object(merfolk).unwrap().tapped);
    assert!(s2.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s2.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(wanderwine_farewell_merfolk_tokens(&s2), 2);

    // Without a Merfolk, only the return.
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WANDERWINE_FAREWELL])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WANDERWINE_FAREWELL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(wanderwine_farewell_merfolk_tokens(&s), 0);
}

/// Wild Unraveling: "As an additional cost to cast this spell, blight 2 or
/// pay {1}. Counter target spell."
#[test]
fn wild_unraveling_counters_a_spell_for_a_blight_or_one_more_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, SERRA_ANGEL])
        .hand(P0, &[WILD_UNRAVELING])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let bolt = spell_at(&s, 0);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();

    let blighted = Payment {
        additional: vec![AdditionalCost::Blight(angel)],
        ..Payment::tap(&islands[..2])
    };
    let b = resolve_top(&cast(
        &s,
        P0,
        &WILD_UNRAVELING,
        vec![Target::Object(bolt)],
        blighted,
    ));
    assert!(b.stack.is_empty());
    assert!(b.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(b.player(P0).life, 20);
    assert_eq!(
        b.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );

    assert!(
        try_cast(
            &s,
            P0,
            &WILD_UNRAVELING,
            vec![Target::Object(bolt)],
            Payment::tap(&islands[..2])
        )
        .is_err(),
        "neither blighted nor paid {{1}}"
    );
    let paid = resolve_top(&cast(
        &s,
        P0,
        &WILD_UNRAVELING,
        vec![Target::Object(bolt)],
        Payment::tap(&islands),
    ));
    assert!(paid.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(
        paid.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
}
