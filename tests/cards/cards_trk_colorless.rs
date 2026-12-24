//! Star Trek (TRK) colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mechanics::station::charge;

use mtg_engine::*;

/// Engineered Explosives enters with a charge counter per color spent
/// (sunburst, rule 702.44a), then destroys each nonland permanent with that
/// mana value.
#[test]
fn engineered_explosives_counts_colors_and_destroys_that_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[ENGINEERED_EXPLOSIVES])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, LLANOWAR_ELVES])
        .battlefield(P0, &[WASTES, WASTES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand(P0, &ENGINEERED_EXPLOSIVES).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    ));
    let ee = s.find_on_battlefield(P0, &ENGINEERED_EXPLOSIVES).unwrap();
    assert_eq!(
        s.object(ee).unwrap().counters.get(&charge()).copied(),
        Some(2)
    );
    let wastes = s.find_all_on_battlefield(P0, &WASTES);
    let index = ability_index(&s, ee, "Sacrifice this artifact");
    let s = resolve_top(&activate(&s, P0, ee, index, vec![], Payment::tap(&wastes)).unwrap());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "mana value 2"
    );
    assert!(
        s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some(),
        "mana value 1"
    );
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "a land");
}

/// Engineered Explosives cast for X = 0 has no counters, so it destroys
/// the nonland permanents with mana value 0 (tokens).
#[test]
fn engineered_explosives_with_no_counters_destroys_mana_value_zero() {
    let s = Scenario::new()
        .hand(P0, &[ENGINEERED_EXPLOSIVES])
        .battlefield(P0, &[WASTES, WASTES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand(P0, &ENGINEERED_EXPLOSIVES).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    ));
    let ee = s.find_on_battlefield(P0, &ENGINEERED_EXPLOSIVES).unwrap();
    assert_eq!(s.object(ee).unwrap().counters.get(&charge()).copied(), None);
    let wastes = s.find_all_on_battlefield(P0, &WASTES);
    let index = ability_index(&s, ee, "Sacrifice this artifact");
    let s = resolve_top(&activate(&s, P0, ee, index, vec![], Payment::tap(&wastes)).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &ENGINEERED_EXPLOSIVES).is_some());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count_of(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn colorless(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Colorless, n)
}

/// Resolves the stack until it is empty or a decision is pending.
fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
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

/// Stations `ship` by tapping `creature` (rule 702.184a).
fn station(s: &GameState, ship: ObjectId, creature: ObjectId) -> GameState {
    let i = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![creature])],
        ..Payment::from_pool()
    };
    resolve_top(&activate(s, P0, ship, i, vec![], payment).unwrap())
}

/// Class-F Shuttlecraft: "{T}: Add one mana of any color. Station. 6+ |
/// Flying, vigilance"
#[test]
fn class_f_shuttlecraft_makes_mana_and_becomes_a_creature_at_six() {
    let s = Scenario::new()
        .battlefield(P0, &[CLASS_F_SHUTTLECRAFT, SERRA_ANGEL, BEAR_CUB])
        .build();
    let ship = s.find_on_battlefield(P0, &CLASS_F_SHUTTLECRAFT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    for color in [ManaType::Red, ManaType::Blue] {
        let m = activate_for_mana(&s, P0, ship, 0, Payment::default(), color).unwrap();
        assert_eq!(m.player(P0).mana_pool.get(color), 1);
    }
    assert!(!s.is_creature(ship));
    // Stationing with Serra Angel (power 4): 4 counters, not yet a creature.
    let s = station(&s, ship, angel);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 4);
    assert!(!s.is_creature(ship));
    // Then the Cub (2): 6 counters, a 2/4 flying, vigilance artifact creature.
    let s = station(&s, ship, bear);
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 6);
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(2), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Vigilance));
}

/// Combadge: "When you cast this spell, copy it. (The copy becomes a token.)
/// Equipped creature has 'Whenever this creature attacks while you control
/// another creature with a Communicator attached to it, this creature can't
/// be blocked this turn.' Equip {2}"
#[test]
fn combadge_copies_itself_when_cast() {
    let s = colorless(Scenario::new(), 3).hand(P0, &[COMBADGE]).build();
    let s = drain(&cast(&s, P0, &COMBADGE, vec![], Payment::from_pool()));
    assert_eq!(count_of(&s, P0, &COMBADGE), 2);
    let tokens = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&COMBADGE) && o.card.is_token)
        .count();
    assert_eq!(tokens, 1, "the copy is a token");
    assert!(s.stack.is_empty());
}

/// Combadge: the equipped creature can't be blocked only while another
/// creature you control has a Communicator attached.
#[test]
fn combadge_attacker_is_unblockable_only_with_another_communicator_creature() {
    let position = |both: bool| {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .attached(P0, &COMBADGE, P0, &BEAR_CUB);
        if both {
            sc = sc.attached(P0, &COMBADGE, P0, &GRIZZLY_BEARS);
        }
        sc.build()
    };
    let blocked = |s: &GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let a = attack(s, P0, &[bear], P1);
        let a = drain(&a);
        let a = advance_until(&a, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &a,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(blocked(&position(false)), "no other Communicator creature");
    assert!(!blocked(&position(true)), "can't be blocked");
}

/// Crystalline Entity: "Flying. When this creature enters, if you cast it,
/// destroy all nonartifact creatures."
#[test]
fn crystalline_entity_destroys_nonartifact_creatures_when_cast() {
    let s = colorless(Scenario::new(), 8)
        .hand(P0, &[CRYSTALLINE_ENTITY])
        .battlefield(P0, &[BEAR_CUB, VEXING_DRONE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let s = drain(&cast(
        &s,
        P0,
        &CRYSTALLINE_ENTITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P0, &VEXING_DRONE).is_some(),
        "an artifact creature"
    );
    let entity = s.find_on_battlefield(P0, &CRYSTALLINE_ENTITY).unwrap();
    assert!(s.has_keyword(entity, Keyword::Flying));
    assert_eq!((s.power(entity), s.toughness(entity)), (Some(7), Some(7)));
}

/// Crystalline Entity: put onto the battlefield without being cast, it
/// destroys nothing.
#[test]
fn crystalline_entity_reanimated_destroys_nothing() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[CRYSTALLINE_ENTITY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let entity = s.find_in_graveyard(P0, &CRYSTALLINE_ENTITY).unwrap();
    let s = drain(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![obj(entity)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CRYSTALLINE_ENTITY).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Cybernetic Specialist: "When this creature enters, surveil 1. {1}, {T}:
/// Put target card from your graveyard on the bottom of your library."
#[test]
fn cybernetic_specialist_surveils_and_recycles_a_graveyard_card() {
    let s = colorless(Scenario::new(), 3)
        .hand(P0, &[CYBERNETIC_SPECIALIST])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[SERRA_ANGEL])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CYBERNETIC_SPECIALIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let spec = s.find_on_battlefield(P0, &CYBERNETIC_SPECIALIST).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, spec, "bottom of your library");
    // Summoning sick: {T} can't be paid the turn it enters.
    assert!(activate(&s, P0, spec, i, vec![obj(bear)], Payment::from_pool()).is_err());
    let mut ready = s.clone();
    ready.object_mut(spec).unwrap().summoning_sick = false;
    assert!(
        activate(&ready, P0, spec, i, vec![obj(angel)], Payment::from_pool()).is_err(),
        "your graveyard"
    );
    let t =
        resolve_top(&activate(&ready, P0, spec, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(t.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let last = *t.player(P0).library.last().unwrap();
    assert_eq!(
        t.object(last).unwrap().card.oracle_id.as_ref(),
        Some(&BEAR_CUB),
        "on the bottom"
    );
}

/// Deep Space 9: "When Deep Space 9 enters and at the beginning of your
/// upkeep, exile the top four cards of your library. Put all permanent cards
/// exiled this way onto the battlefield."
#[test]
fn deep_space_9_puts_the_permanents_of_the_top_four_onto_the_battlefield() {
    let s = colorless(Scenario::new(), 9)
        .hand(P0, &[DEEP_SPACE_9])
        .library(
            P0,
            &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST, SHOCK, GRIZZLY_BEARS],
        )
        .build();
    let s = drain(&cast(&s, P0, &DEEP_SPACE_9, vec![], Payment::from_pool()));
    assert!(s.pending.is_none(), "\"all\": nothing to choose");
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &LIGHTNING_BOLT).is_none());
    assert!(s.find_on_battlefield(P0, &SHOCK).is_none());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "fifth card"
    );
    assert_eq!(s.exile.len(), 2, "the instants stay exiled");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Deep Space 9: the upkeep trigger, and "9+ | Creatures you control get
/// +3/+3."
#[test]
fn deep_space_9_triggers_each_upkeep_and_pumps_at_nine() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DEEP_SPACE_9, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.number == 2);
    let s = drain(&s);
    assert!(s.pending.is_none(), "\"all\": nothing to choose");
    assert_eq!(count_of(&s, P0, &FOREST), 4);
    // 9+: creatures get +3/+3 (not before).
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
    let big = Scenario::new()
        .battlefield(P0, &[DEEP_SPACE_9, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &DEEP_SPACE_9, charge(), 9)
        .build();
    let bear = big.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = big.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(big.power(bear), Some(5));
    assert_eq!(big.power(theirs), Some(2), "creatures you control");
    let ds9 = big.find_on_battlefield(P0, &DEEP_SPACE_9).unwrap();
    assert!(!big.is_creature(ds9), "not a creature");
}

/// Isolinear Processor: "{T}: Add {C}. Spend this mana only to cast an
/// artifact spell or activate an ability of an artifact source. {2}, {T}:
/// Draw a card, then discard a card."
#[test]
fn isolinear_processor_mana_is_restricted_to_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[ISOLINEAR_PROCESSOR])
        .hand(P0, &[TRICORDER, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ip = s.find_on_battlefield(P0, &ISOLINEAR_PROCESSOR).unwrap();
    let m = activate_for_mana(&s, P0, ip, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(m.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // The Cub ({1}{G}) can't use it for the generic part.
    assert!(
        try_cast(&m, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not an artifact spell"
    );
    // An artifact spell can.
    let c = cast(&m, P0, &TRICORDER, vec![], Payment::from_pool());
    assert_eq!(c.stack.len(), 1);
}

/// Isolinear Processor: the loot.
#[test]
fn isolinear_processor_loots() {
    let s = colorless(Scenario::new(), 2)
        .battlefield(P0, &[ISOLINEAR_PROCESSOR])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let ip = s.find_on_battlefield(P0, &ISOLINEAR_PROCESSOR).unwrap();
    let i = ability_index(&s, ip, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, ip, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Replicator: "When this artifact enters, create a Food token. {2}, {T}:
/// Create a tapped token that's a copy of target token you control."
#[test]
fn replicator_makes_food_and_copies_a_token() {
    let s = colorless(Scenario::new(), 4)
        .hand(P0, &[REPLICATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = drain(&cast(&s, P0, &REPLICATOR, vec![], Payment::from_pool()));
    let food = |s: &GameState, p: PlayerId| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Food Token")
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(food(&s, P0).len(), 1);
    let rep = s.find_on_battlefield(P0, &REPLICATOR).unwrap();
    let i = ability_index(&s, rep, "Create a tapped token");
    let mut ready = s.clone();
    ready.object_mut(rep).unwrap().summoning_sick = false;
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // A token you control, not a nontoken permanent and not an opponent's.
    assert!(
        activate(&ready, P0, rep, i, vec![obj(rep)], Payment::from_pool()).is_err(),
        "not a token"
    );
    assert!(activate(&ready, P0, rep, i, vec![obj(bears)], Payment::from_pool()).is_err());
    let f = food(&ready, P0)[0];
    let t = resolve_top(&activate(&ready, P0, rep, i, vec![obj(f)], Payment::from_pool()).unwrap());
    let foods = food(&t, P0);
    assert_eq!(foods.len(), 2);
    let copy = foods.into_iter().find(|id| *id != f).unwrap();
    assert!(t.object(copy).unwrap().tapped, "tapped");
    assert!(t.object(copy).unwrap().card.is_token);
}

/// Sickbay: "Whenever a creature you control enters, you gain 1 life. At the
/// beginning of combat on your turn, put X +1/+1 counters on target creature
/// you control, where X is one plus the amount of life you gained this turn."
#[test]
fn sickbay_gains_life_and_scales_its_counters_with_it() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[SICKBAY, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = drain(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 21, "a creature you control entered");
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "two creatures to choose from: {:?}",
        s.pending
    );
    let s = choose_targets(&s, P0, vec![obj(grizzly)]);
    let s = drain(&s);
    assert_eq!(plus(&s, grizzly), 2, "one plus the 1 life gained");
}

/// Sickbay: with no life gained, one counter; an opponent's creature entering
/// gains nothing.
#[test]
fn sickbay_puts_one_counter_when_you_gained_no_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SICKBAY, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        refused_targets(
            &s,
            vec![obj(s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap())]
        ),
        "only your creatures"
    );
    let s = choose_targets(&s, P0, vec![obj(grizzly)]);
    let s = drain(&s);
    assert_eq!(plus(&s, grizzly), 1);
}

/// Tea, Earl Grey, Hot: "When this artifact enters, draw a card. {2}, {T},
/// Sacrifice this artifact: Choose one — 2 damage to target opponent; or you
/// gain 3 life."
#[test]
fn tea_earl_grey_hot_draws_then_burns_or_heals() {
    let position = || {
        colorless(Scenario::new(), 4)
            .hand(P0, &[TEA_EARL_GREY_HOT])
            .library(P0, &[FOREST, PLAINS])
            .build()
    };
    let s = drain(&cast(
        &position(),
        P0,
        &TEA_EARL_GREY_HOT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let tea = s.find_on_battlefield(P0, &TEA_EARL_GREY_HOT).unwrap();
    assert!(s.characteristics(tea).unwrap().has_subtype("Food"));
    let mut ready = s.clone();
    ready.object_mut(tea).unwrap().summoning_sick = false;
    let i = ability_index(&ready, tea, "Choose one");
    let go = |mode: usize, targets: Vec<Target>| {
        apply(
            &ready,
            GameAction::activate(P0, tea, i)
                .mode(mode)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let dmg = resolve_top(&go(0, vec![Target::Player(P1)]).unwrap());
    assert_eq!(dmg.player(P1).life, 18);
    assert!(dmg.find_on_battlefield(P0, &TEA_EARL_GREY_HOT).is_none());
    let heal = resolve_top(&go(1, vec![]).unwrap());
    assert_eq!(heal.player(P0).life, 23);
    assert_eq!(heal.player(P1).life, 20);
}

/// Tricorder: "Equipped creature gets +1/+1. Whenever equipped creature
/// attacks, surveil 1. Equip {1}"
#[test]
fn tricorder_pumps_and_surveils_when_the_equipped_creature_attacks() {
    let s = colorless(Scenario::new(), 1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &TRICORDER, P0, &BEAR_CUB)
        .library(P0, &[FOREST, PLAINS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(grizzly), Some(2));
    // Another creature attacking doesn't surveil.
    let other = drain(&attack(&s, P0, &[grizzly], P1));
    assert!(other.pending.is_none());
    let a = drain(&attack(&s, P0, &[bear], P1));
    assert!(matches!(
        a.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Tricorder: equip {1}.
#[test]
fn tricorder_equips_for_one() {
    let s = colorless(Scenario::new(), 1)
        .battlefield(P0, &[BEAR_CUB, TRICORDER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let tri = s.find_on_battlefield(P0, &TRICORDER).unwrap();
    let i = ability_index(&s, tri, "Equip");
    let s = resolve_top(&activate(&s, P0, tri, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
}

/// Type-2 Phaser: "When this Equipment enters, tap target creature an
/// opponent controls and put a stun counter on it. Equipped creature gets
/// +3/+0. Equip {3}"
#[test]
fn type_2_phaser_stuns_a_creature_and_equips() {
    let s = colorless(Scenario::new(), 5)
        .hand(P0, &[TYPE_2_PHASER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &TYPE_2_PHASER, vec![], Payment::from_pool()));
    assert!(
        refused_targets(&s, vec![obj(bear)]),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    let o = s.object(angel).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 1);
    let ph = s.find_on_battlefield(P0, &TYPE_2_PHASER).unwrap();
    let i = ability_index(&s, ph, "Equip");
    let s = resolve_top(&activate(&s, P0, ph, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
}

/// U.S.S. Cerritos, Following Up: "When U.S.S. Cerritos enters, create two
/// 1/1 red Officer creature tokens. Station. 6+ | Flying"
#[test]
fn uss_cerritos_makes_two_officers_and_flies_at_six() {
    let s = colorless(Scenario::new(), 5)
        .hand(P0, &[U_S_S_CERRITOS_FOLLOWING_UP])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = drain(&cast(
        &s,
        P0,
        &U_S_S_CERRITOS_FOLLOWING_UP,
        vec![],
        Payment::from_pool(),
    ));
    let officers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Officer Token")
        .count();
    assert_eq!(officers, 2);
    let ship = s
        .find_on_battlefield(P0, &U_S_S_CERRITOS_FOLLOWING_UP)
        .unwrap();
    assert!(!s.is_creature(ship));
    let s = station(&s, ship, angel);
    assert!(!s.is_creature(ship), "4 counters");
    let s = station(&s, ship, bear);
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Flying));
}

/// U.S.S. Enterprise-D, Galaxy-Class: "Whenever one or more charge counters
/// are put on U.S.S. Enterprise-D for the first time each turn, exile the top
/// card of your library. You may play that card this turn. Station. 7+ |
/// Flying, vigilance"
#[test]
fn uss_enterprise_d_exiles_a_card_the_first_time_each_turn_charge_is_added() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[U_S_S_ENTERPRISE_D_GALAXY_CLASS, SERRA_ANGEL, BEAR_CUB],
        )
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_ENTERPRISE_D_GALAXY_CLASS)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let first = drain(&station(&s, ship, angel));
    assert_eq!(first.player(P0).library.len(), 2, "exiled the top card");
    let forest = exiled_forest(&first);
    // Playable this turn.
    let played = act(&first, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    // The second time this turn: no more.
    let second = drain(&station(&first, ship, bear));
    assert_eq!(second.player(P0).library.len(), 2);
    assert_eq!(second.object(ship).unwrap().counter(&charge()), 6);
    assert!(!second.is_creature(ship), "7+");
}

fn exiled_forest(s: &GameState) -> ObjectId {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap()
}

/// Enterprise-D: "7+ | Flying, vigilance" and a fresh turn re-arms the
/// trigger.
#[test]
fn uss_enterprise_d_is_a_flying_vigilant_creature_at_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[U_S_S_ENTERPRISE_D_GALAXY_CLASS])
        .counters(P0, &U_S_S_ENTERPRISE_D_GALAXY_CLASS, charge(), 7)
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_ENTERPRISE_D_GALAXY_CLASS)
        .unwrap();
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(5)));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Vigilance));
}

/// Warp Core: "When this artifact enters, you may search your library for a
/// basic land card, reveal it, put it into your hand, then shuffle. {1}, {T}:
/// Put two charge counters on target Spacecraft. Activate only as a
/// sorcery."
#[test]
fn warp_core_fetches_a_basic_land_and_charges_a_spacecraft() {
    let s = colorless(Scenario::new(), 5)
        .hand(P0, &[WARP_CORE])
        .battlefield(P0, &[CLASS_F_SHUTTLECRAFT, BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, FOREST, GRIZZLY_BEARS])
        .build();
    let ship = s.find_on_battlefield(P0, &CLASS_F_SHUTTLECRAFT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &WARP_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })) || s.pending.is_some());
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ) {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // {1}, {T}: two charge counters on a Spacecraft, not on a creature.
    let core = s.find_on_battlefield(P0, &WARP_CORE).unwrap();
    let mut ready = s.clone();
    ready.object_mut(core).unwrap().summoning_sick = false;
    let i = ability_index(&ready, core, "charge counters");
    assert!(activate(&ready, P0, core, i, vec![obj(bear)], Payment::from_pool()).is_err());
    let t =
        resolve_top(&activate(&ready, P0, core, i, vec![obj(ship)], Payment::from_pool()).unwrap());
    assert_eq!(t.object(ship).unwrap().counter(&charge()), 2);
    // Sorcery speed.
    let c = advance_until(&ready, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(activate(&c, P0, core, i, vec![obj(ship)], Payment::from_pool()).is_err());
}

/// Warp Core: declining the search.
#[test]
fn warp_core_may_decline_the_search() {
    let s = colorless(Scenario::new(), 2)
        .hand(P0, &[WARP_CORE])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &WARP_CORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ) {
        option(&s, P0, 0)
    } else {
        choose(&s, P0, vec![])
    };
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Sickbay: X sums the life gained (3 in one event), not the number of
/// gains: 1 + 3 = 4 counters.
#[test]
fn sickbay_sums_the_life_gained_this_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[SICKBAY, GRIZZLY_BEARS, TEA_EARL_GREY_HOT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let tea = s.find_on_battlefield(P0, &TEA_EARL_GREY_HOT).unwrap();
    let i = ability_index(&s, tea, "Choose one");
    let s = resolve_top(
        &apply(
            &s,
            GameAction::activate(P0, tea, i)
                .mode(1)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 23);
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(grizzly)])
    } else {
        s
    };
    let s = drain(&s);
    assert_eq!(plus(&s, grizzly), 4, "one plus the 3 life gained");
}

/// Sickbay: a creature that enters under an opponent's control gains you
/// nothing.
#[test]
fn sickbay_ignores_an_opponents_creature_entering() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .battlefield(P0, &[SICKBAY])
        .hand(P1, &[BEAR_CUB])
        .build();
    let s = drain(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Tea, Earl Grey, Hot: the damage mode targets an opponent, not yourself.
#[test]
fn tea_earl_grey_hot_damage_cannot_target_yourself() {
    let s = colorless(Scenario::new(), 2)
        .battlefield(P0, &[TEA_EARL_GREY_HOT])
        .build();
    let tea = s.find_on_battlefield(P0, &TEA_EARL_GREY_HOT).unwrap();
    let i = ability_index(&s, tea, "Choose one");
    let go = |target: PlayerId| {
        apply(
            &s,
            GameAction::activate(P0, tea, i)
                .mode(0)
                .targets(vec![Target::Player(target)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(P0).is_err(), "target opponent");
    assert!(go(P1).is_ok());
}

/// Isolinear Processor: its mana pays for an artifact's activated ability
/// but not another permanent's.
#[test]
fn isolinear_processor_mana_pays_artifact_abilities_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ISOLINEAR_PROCESSOR, TEA_EARL_GREY_HOT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ip = s.find_on_battlefield(P0, &ISOLINEAR_PROCESSOR).unwrap();
    let tea = s.find_on_battlefield(P0, &TEA_EARL_GREY_HOT).unwrap();
    let m = activate_for_mana(&s, P0, ip, 0, Payment::default(), ManaType::Colorless).unwrap();
    // {2} for Tea's ability: the restricted {C} plus the plain {C}.
    let i = ability_index(&m, tea, "Choose one");
    let gain = apply(
        &m,
        GameAction::activate(P0, tea, i)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(gain.is_ok(), "an artifact source's ability");
    // General Chang is no artifact: its {1} can't use the restricted mana
    // (the plain {C} is spent first on a different attempt).
    let drained = Scenario::new()
        .battlefield(
            P0,
            &[ISOLINEAR_PROCESSOR, GENERAL_CHANG_COLD_WARRIOR, BEAR_CUB],
        )
        .build();
    let ip = drained
        .find_on_battlefield(P0, &ISOLINEAR_PROCESSOR)
        .unwrap();
    let chang_id = drained
        .find_on_battlefield(P0, &GENERAL_CHANG_COLD_WARRIOR)
        .unwrap();
    let bear_id = drained.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let m =
        activate_for_mana(&drained, P0, ip, 0, Payment::default(), ManaType::Colorless).unwrap();
    let j = ability_index(&m, chang_id, "Sacrifice a creature");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear_id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&m, P0, chang_id, j, vec![], payment).is_err(),
        "not an artifact source"
    );
}

/// Enterprise-D: a fresh turn re-arms the "first time each turn" trigger.
#[test]
fn uss_enterprise_d_triggers_again_on_a_later_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[U_S_S_ENTERPRISE_D_GALAXY_CLASS, SERRA_ANGEL, BEAR_CUB],
        )
        .library(
            P0,
            &[FOREST, PLAINS, ISLAND, FOREST, FOREST, FOREST, FOREST],
        )
        .unknown_library(P1, 5)
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_ENTERPRISE_D_GALAXY_CLASS)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let first = drain(&station(&s, ship, angel));
    assert_eq!(first.player(P0).library.len(), 6, "exiled the top card");
    let later = advance_until(&first, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let library = later.player(P0).library.len();
    let second = drain(&station(&later, ship, bear));
    assert_eq!(second.player(P0).library.len(), library - 1, "exiled again");
}

/// Enterprise-D: only charge counters count: a +1/+1 counter put on it first
/// doesn't use up the turn's first trigger.
#[test]
fn uss_enterprise_d_ignores_other_counters_for_its_first_time() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[U_S_S_ENTERPRISE_D_GALAXY_CLASS, SERRA_ANGEL])
        .hand(P0, &[SEEDPOD_CARETAKER])
        .library(P0, &[FOREST, PLAINS, ISLAND])
        .build();
    let ship = s
        .find_on_battlefield(P0, &U_S_S_ENTERPRISE_D_GALAXY_CLASS)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SEEDPOD_CARETAKER,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&option(&c, P0, 0), P0, vec![obj(ship)]));
    assert_eq!(plus(&c, ship), 1, "a +1/+1 counter on the Spacecraft");
    assert_eq!(c.player(P0).library.len(), 3, "no exile yet");
    let c = drain(&station(&c, ship, angel));
    assert_eq!(c.player(P0).library.len(), 2, "the first charge counters");
}

/// The Holodeck: "Once during each of your turns, you may play a permanent
/// card you own from outside the game or from your graveyard" (rules
/// 400.11b, 601.3): once in all, permanent cards only.
#[test]
fn the_holodeck_plays_one_permanent_card_from_outside_the_game_or_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HOLODECK])
        .sideboard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // Not an instant.
    let bolt = GameAction::cast(P0, CardToPlay::outside(0))
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, bolt, &ApplyFlags::NONE).is_err());
    let s = act(
        &s,
        GameAction::cast(P0, CardToPlay::outside(1))
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Used for this turn: the Forest stays in the graveyard.
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// The Holodeck plays a land from the graveyard as the turn's land play.
#[test]
fn the_holodeck_plays_a_land_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HOLODECK])
        .graveyard(P0, &[FOREST])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 1);
}
