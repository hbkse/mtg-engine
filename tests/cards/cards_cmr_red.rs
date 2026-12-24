//! Behaviour tests for the red cards whose first printing in scope is in
//! Commander Legends (CMR): each test puts the card in a position and checks
//! it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The creature deals the damage, however much more than its toughness; the
/// red Equipment is what targets.
#[test]
fn blazing_sunsteel_throws_back_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BLAZING_SUNSTEEL, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SILVER_KNIGHT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 2));
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![on(bears)]);
    let knight = bf(&s, P1, &SILVER_KNIGHT);
    let at_the_knight = GameAction::ChooseTargets {
        player: P0,
        targets: vec![on(knight)],
    };
    assert!(
        apply(&s, at_the_knight, &ApplyFlags::NONE).is_err(),
        "protection from red"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Two Pirates hitting at once exile one card, castable with any color of
/// mana, this turn only.
#[test]
fn breeches_plunders_a_card_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BREECHES_BRAZEN_PLUNDERER, BOARDING_PARTY, MOUNTAIN])
        .library(P1, &[UNSUMMON, FOREST, FOREST])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let (breeches, party) = (
        bf(&s, P0, &BREECHES_BRAZEN_PLUNDERER),
        bf(&s, P0, &BOARDING_PARTY),
    );
    let s = attack(&s, P0, &[breeches, party], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    let unsummon = exiled(&s, &UNSUMMON);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let cast =
        |s: &GameState| cast_from(s, P0, unsummon, vec![on(party)], Payment::tap(&[mountain]));
    let used = resolve_top(&cast(&s).unwrap());
    assert!(used.find_in_hand(P0, &BOARDING_PARTY).is_some());
    let later = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    assert!(cast(&later).is_err(), "this turn");
}

/// Noncombat damage counts too, but only a Pirate's.
#[test]
fn breeches_plunders_for_any_damage_a_pirate_deals() {
    let hit = |pirate: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[BREECHES_BRAZEN_PLUNDERER, pirate.clone()])
            .attached(P0, &BLAZING_SUNSTEEL, P0, &pirate)
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .library(P1, &[FOREST, FOREST])
            .build();
        let host = bf(&s, P0, &pirate);
        let s = play(&s, P0, &SHOCK, vec![on(host)]);
        let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        assert_eq!(s.player(P1).life, 18);
        s.exile.len()
    };
    assert_eq!(hit(BOARDING_PARTY), 1);
    assert_eq!(hit(HILL_GIANT), 0);
}

#[test]
fn coercive_recruiter_borrows_a_creature_for_each_pirate() {
    let s = Scenario::new()
        .hand(P0, &[COERCIVE_RECRUITER, IMPULSIVE_PILFERER, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let start = play(&s, P0, &COERCIVE_RECRUITER, vec![]);
    let s = resolve_top(&choose_targets(&start, P0, vec![on(giant)]));
    let o = s.object(giant).unwrap();
    assert!(o.controller == P0 && !o.tapped);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let types = |s: &GameState| {
        let c = s.characteristics(giant).unwrap();
        (c.has_subtype("Giant"), c.has_subtype("Pirate"))
    };
    assert_eq!(types(&s), (true, true));
    // Another Pirate triggers it, another creature doesn't.
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(bears.pending.is_none() && bears.stack.is_empty());
    let pilferer = play(&s, P0, &IMPULSIVE_PILFERER, vec![]);
    let recruiter = bf(&pilferer, P0, &COERCIVE_RECRUITER);
    choose_targets(&pilferer, P0, vec![on(recruiter)]);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(giant).unwrap().controller, P1);
    assert_eq!(types(&s), (true, false));
}

fn dargo_costs(s: &GameState, red: u32, sacrifices: &[ObjectId]) -> bool {
    let s = Scenario::new().mana(P0, ManaType::Red, red).add_to(s);
    let payment = Payment {
        additional: sacrifices
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    try_cast(&s, P0, &DARGO_THE_SHIPWRECKER, vec![], payment).is_ok()
}

/// {2} less for each permanent sacrificed (one that's both an artifact and a
/// creature counts once), as an additional cost or earlier this turn, never
/// below {R}.
#[test]
fn dargo_costs_less_for_each_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[DARGO_THE_SHIPWRECKER])
        .battlefield(
            P0,
            &[
                BLOODTHRONE_VAMPIRE,
                GRIZZLY_BEARS,
                ORNITHOPTER,
                SOL_RING,
                HILL_GIANT,
                MOUNTAIN,
            ],
        )
        .build();
    let [bears, thopter, ring, giant, mountain] =
        [GRIZZLY_BEARS, ORNITHOPTER, SOL_RING, HILL_GIANT, MOUNTAIN].map(|c| bf(&s, P0, &c));
    let costs = |s: &GameState, sacrifices: &[ObjectId], n: u32| {
        assert!(dargo_costs(s, n, sacrifices), "{n} for {sacrifices:?}");
        assert!(!dargo_costs(s, n - 1, sacrifices), "not {}", n - 1);
    };
    costs(&s, &[], 7);
    costs(&s, &[thopter], 5);
    costs(&s, &[thopter, ring], 3);
    costs(&s, &[thopter, ring, giant, bears], 1);
    assert!(!dargo_costs(&s, 7, &[mountain]));
    // Sacrificed earlier this turn.
    let vampire = bf(&s, P0, &BLOODTHRONE_VAMPIRE);
    let i = ability_index(&s, vampire, "Sacrifice a creature");
    let s = resolve_top(&activate(&s, P0, vampire, i, vec![], sacrificing(bears)).unwrap());
    costs(&s, &[], 5);
    costs(&s, &[thopter], 3);
    // A Treasure cracked for one of the five mana counts as well.
    let treasure = cards::token(&cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new().permanent(P0, treasure).add_to(&s);
    let treasure = *s.permanents_controlled_by(P0).last().unwrap();
    let red = ManaType::Red;
    let s = activate_for_mana(&s, P0, treasure, 0, Payment::default(), red).unwrap();
    costs(&s, &[], 2);
}

/// One reflexive trigger for each card drawn; the opponent may decline.
#[test]
fn explosion_of_riches_deals_five_for_each_card_drawn() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSION_OF_RICHES])
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[FOREST; 2])
        .library(P1, &[FOREST; 2])
        .build();
    let s = play(&s, P0, &EXPLOSION_OF_RICHES, vec![]);
    for (answer, life) in [(0, 15), (1, 10)] {
        let s = option(&s, P1, answer);
        assert_eq!(s.stack.len(), answer + 1);
        let s = resolve_stack(&s);
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P1).hand.len(), answer);
        assert_eq!((s.player(P0).life, s.player(P1).life), (20, life));
    }
}

/// Only a commander spell gets cascade.
#[test]
fn flamekin_herald_leaves_other_spells_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEKIN_HERALD])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

fn jeskas_will_position() -> GameState {
    Scenario::new()
        .hand(P0, &[JESKAS_WILL])
        .unknown_hand(P1, 4)
        .library(P0, &[LIGHTNING_BOLT, MOUNTAIN, HILL_GIANT, FOREST, FOREST])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 3)
        .build()
}

#[test]
fn jeskas_will_adds_red_for_the_opponents_hand() {
    let s = jeskas_will_position();
    let with = |targets| {
        let pay = Payment::from_pool();
        resolve_top(&cast_mode(&s, P0, &JESKAS_WILL, targets, pay, Some(0)))
    };
    let s = with(vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    assert!(s.exile.is_empty());
}

/// Three cards playable this turn, for their costs.
#[test]
fn jeskas_will_exiles_three_to_play_this_turn() {
    let s = jeskas_will_position();
    let pay = Payment::from_pool();
    let s = resolve_top(&cast_mode(&s, P0, &JESKAS_WILL, vec![], pay, Some(1)));
    assert_eq!(s.exile.len(), 3);
    let (bolt, mountain) = (exiled(&s, &LIGHTNING_BOLT), exiled(&s, &MOUNTAIN));
    let face = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, bolt, face.clone(), Payment::from_pool()).is_err());
    let landed = act(&s, GameAction::play_land(P0, mountain).build());
    let mountain = bf(&landed, P0, &MOUNTAIN);
    let pay = Payment::tap(&[mountain]);
    assert!(cast_from(&landed, P0, bolt, face.clone(), pay.clone()).is_ok());
    let later = advance_until(&landed, |s| {
        s.turn.active_player == P1 && s.priority == Some(P0)
    });
    assert!(cast_from(&later, P0, bolt, face, pay).is_err());
}

#[test]
fn jeskas_will_chooses_one_without_a_commander() {
    let s = jeskas_will_position();
    let card = s.find_in_hand(P0, &JESKAS_WILL).unwrap();
    let both = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
}

/// Its hit untaps the team and adds a combat, in which it can attack a
/// planeswalker but not the player again; the others can.
#[test]
fn port_razer_attacks_each_player_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PORT_RAZER, GRIZZLY_BEARS])
        .battlefield(P1, &[CHANDRA_FIRE_ARTISAN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let (razer, bears) = (bf(&s, P0, &PORT_RAZER), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[razer, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P1).life, 14);
    let s = resolve_top(&s);
    assert!(!s.object(razer).unwrap().tapped && !s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[razer], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
    let chandra = bf(&s, P1, &CHANDRA_FIRE_ARTISAN);
    let at_chandra = vec![AttackDeclaration {
        attacker: razer,
        target: AttackTarget::Planeswalker(chandra),
    }];
    act(&s, GameAction::declare_attackers(P0, at_chandra).build());
    // The next turn it can attack them again.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[razer], P1).is_ok());
}

/// A first attack at a planeswalker isn't one at its controller.
#[test]
fn port_razer_may_attack_the_player_after_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[PORT_RAZER, PORT_RAZER])
        .permanent(P1, test_jace())
        .step(Step::DeclareAttackers)
        .build();
    let razers: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(PORT_RAZER))
        .collect();
    let jace = s.permanents_controlled_by(P1)[0];
    let attacks = vec![
        AttackDeclaration {
            attacker: razers[0],
            target: AttackTarget::Planeswalker(jace),
        },
        AttackDeclaration {
            attacker: razers[1],
            target: AttackTarget::Player(P1),
        },
    ];
    let s = act(&s, GameAction::declare_attackers(P0, attacks).build());
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[razers[0]], P1).is_ok());
    assert!(try_declare_attack(&s, P0, &[razers[1]], P1).is_err());
}

fn soulfire_position(library: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[SOULFIRE_ERUPTION])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, SHIVAN_DRAGON, CHANDRA_FIRE_ARTISAN])
        .library(P0, library)
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::Red, 9)
        .build()
}

fn marked(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().damage as u32
}

/// The active player's targets first, then the opponent's in the order the
/// caster chooses, each choice made after the damage before it.
#[test]
fn soulfire_eruption_goes_target_by_target() {
    let library = [SHOCK, FOREST, GRIZZLY_BEARS, SHIVAN_DRAGON, LIGHTNING_BOLT];
    let s = soulfire_position(&library);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let targets = vec![on(giant), Target::Player(P1), on(dragon), on(angel)];
    let s = play(&s, P0, &SOULFIRE_ERUPTION, targets);
    // Yours first (Shock, mana value 1), with no choice to make.
    assert_eq!((marked(&s, angel), s.exile.len()), (1, 1));
    // Then theirs: the Dragon (1) rather than the player (0).
    let s = choose(&s, P0, vec![dragon]);
    assert_eq!(s.exile.len(), 1, "nothing exiled before the choice");
    assert_eq!(
        queries::choice_labels(&s),
        [
            "Exile it, then deal X damage to that player",
            "Exile it, then deal X damage to each permanent",
        ]
    );
    let s = option(&s, P0, 1);
    assert_eq!((marked(&s, dragon), s.exile.len()), (0, 2), "a land");
    // The player (Grizzly Bears), and the Giant is what's left.
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 20);
    // The exiled cards may be played, the next turn too.
    let forest = exiled(&s, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    let next = advance_until(&next, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(
        apply(
            &next,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// A planeswalker and both players; no targets at all is legal too.
#[test]
fn soulfire_eruption_hits_players_and_planeswalkers() {
    let library = [HILL_GIANT, GRIZZLY_BEARS, SHOCK, FOREST];
    let s = soulfire_position(&library);
    let chandra = bf(&s, P1, &CHANDRA_FIRE_ARTISAN);
    let targets = vec![Target::Player(P1), on(chandra), Target::Player(P0)];
    let hit = play(&s, P0, &SOULFIRE_ERUPTION, targets);
    assert_eq!(hit.player(P0).life, 16);
    let hit = option(&hit, P0, 0);
    assert_eq!(hit.player(P1).life, 18);
    assert_eq!(
        hit.object(chandra).unwrap().counter(&CounterKind::Loyalty),
        3
    );
    let none = play(&s, P0, &SOULFIRE_ERUPTION, vec![]);
    assert!(none.pending.is_none() && none.exile.is_empty());
    let mountain_like = bf(&s, P0, &SERRA_ANGEL);
    let twice = vec![on(mountain_like), on(mountain_like)];
    assert!(try_cast(&s, P0, &SOULFIRE_ERUPTION, twice, Payment::from_pool()).is_err());
}

/// A target that has become illegal gets no card.
#[test]
fn soulfire_eruption_skips_an_illegal_target() {
    let s = soulfire_position(&[SHOCK, GRIZZLY_BEARS, FOREST]);
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    let targets = vec![on(giant), Target::Player(P1)];
    let s = cast(&s, P0, &SOULFIRE_ERUPTION, targets, Payment::from_pool());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![on(giant)]);
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, s.exile.len()), (19, 1));
}

/// The highest number is dealt as damage to whoever chose it; whoever didn't
/// choose the lowest discards their hand and draws seven.
#[test]
fn wheel_of_misfortune_turns_for_the_higher_number() {
    let start = Scenario::new()
        .hand(P0, &[WHEEL_OF_MISFORTUNE, HILL_GIANT, FOREST])
        .hand(P1, &[SHOCK, FOREST, FOREST])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Red, 3)
        .build();
    let start = play(&start, P0, &WHEEL_OF_MISFORTUNE, vec![]);
    let game = |numbers: [usize; 2]| {
        let s = option(&option(&start, P0, numbers[0]), P1, numbers[1]);
        assert!(s.pending.is_none());
        [P0, P1].map(|p| (s.player(p).life, s.player(p).hand.len()))
    };
    assert_eq!(game([3, 1]), [(17, 7), (20, 3)]);
    assert_eq!(game([0, 5]), [(20, 2), (15, 7)]);
    // The highest is the lowest too.
    assert_eq!(game([4, 4]), [(16, 2), (16, 3)]);
    assert_eq!(game([0, 0]), [(20, 2), (20, 3)]);
}

// ----- Jeska, Thrice Reborn -----

fn jeska(others: &[OracleId], loyalty: u32) -> Scenario {
    Scenario::new()
        .battlefield(P0, &[JESKA_THRICE_REBORN])
        .battlefield(P0, others)
        .counters(P0, &JESKA_THRICE_REBORN, CounterKind::Loyalty, loyalty)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

/// With no commander to cast (rule 903.8), she enters with no loyalty and
/// dies (704.5i).
#[test]
fn jeska_enters_with_a_counter_for_each_commander_cast() {
    let s = Scenario::new()
        .hand(P0, &[JESKA_THRICE_REBORN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &JESKA_THRICE_REBORN, vec![]);
    assert!(s.find_in_graveyard(P0, &JESKA_THRICE_REBORN).is_some());
    // Were every spell a commander: those cast from the command zone, not
    // herself from the hand.
    let s = Scenario::new()
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, test_commander())
        .card_in_hand(P0, with_commanders(&JESKA_THRICE_REBORN))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_test_commanders(&s, P0, 2);
    let s = play(&s, P0, &JESKA_THRICE_REBORN, vec![]);
    let jeska = bf(&s, P0, &JESKA_THRICE_REBORN);
    let loyalty = s.object(jeska).unwrap().counter(&CounterKind::Loyalty);
    assert_eq!(loyalty, 2);
}

/// Rulings: only the combat damage to the opponent is tripled, trample's
/// too; twice, it's multiplied by nine.
#[test]
fn jeska_triples_combat_damage_to_opponents() {
    let zero = |s: &GameState, bear: ObjectId| {
        let jeska = bf(s, P0, &JESKA_THRICE_REBORN);
        let i = ability_index(s, jeska, "Choose target creature");
        let on = vec![Target::Object(bear)];
        resolve_top(&activate(s, P0, jeska, i, on, Payment::default()).unwrap())
    };
    let s = jeska(&[GRIZZLY_BEARS, HILL_GIANT], 1).build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = zero(&s, bears);
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20 - 6 - 3);
    // It has ended by her controller's next turn; again there, once.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 11 - 2);
}

#[test]
fn jeska_deals_x_damage_to_up_to_three_targets() {
    let s = jeska(&[], 3).battlefield(P1, &[GRIZZLY_BEARS]).build();
    let jeska = bf(&s, P0, &JESKA_THRICE_REBORN);
    let i = ability_index(&s, jeska, "Jeska deals X damage");
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let on = vec![Target::Object(bears), Target::Player(P1)];
    let s = activate_x(&s, P0, jeska, i, on, Payment::default(), 2).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let left = s.object(jeska).unwrap().counters.get(&CounterKind::Loyalty);
    assert_eq!(left, Some(&1));
}

/// Back to hand from the graveyard for a spell with cascade, printed (itself
/// a second copy) or not, and not for a spell without.
#[test]
fn aurora_phoenix_returns_for_a_spell_with_cascade() {
    let s = Scenario::new()
        .graveyard(P0, &[AURORA_PHOENIX])
        .hand(P0, &[AURORA_PHOENIX, LIGHTNING_BOLT])
        .library(P0, &[FOREST, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(s.stack.is_empty() && s.player(P0).hand.len() == 1);
    let s = cast(&s, P0, &AURORA_PHOENIX, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "the spell, its cascade and the trigger");
    let s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    assert!(s.find_in_hand(P0, &AURORA_PHOENIX).is_some());
}

/// With no commander there's nothing to put; were the card in the command
/// zone one, it comes with haste and goes back, unless it left meanwhile.
#[test]
fn hellkite_courser_borrows_a_commander() {
    let position = |courser: CardDefinition| {
        let s = Scenario::new()
            .card_in_hand(P0, courser)
            .hand(P0, &[LIGHTNING_BOLT])
            .card_in_command_zone(P0, registry::card(&GRIZZLY_BEARS).unwrap())
            .card_in_command_zone(P1, registry::card(&HILL_GIANT).unwrap())
            .mana(P0, ManaType::Red, 7)
            .build();
        play(&s, P0, &HELLKITE_COURSER, vec![])
    };
    let plain = position(registry::card(&HELLKITE_COURSER).unwrap());
    let plain = resolve_top(&plain);
    assert!(plain.pending.is_none());
    assert!(plain.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());

    let s = resolve_top(&position(with_commanders(&HELLKITE_COURSER)));
    let bears = s
        .objects
        .values()
        .find(|o| o.zone == Zone::Command && o.owner == P0)
        .unwrap()
        .id;
    let in_command_zone = |s: &GameState| {
        s.objects
            .values()
            .filter(|o| o.zone == Zone::Command && s.card_in_command_zone(o.id))
            .count()
    };
    let declined = through_end_step(&choose(&s, P0, vec![]));
    assert_eq!(in_command_zone(&declined), 2);
    let s = choose(&s, P0, vec![bears]);
    let there = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(there, Keyword::Haste));
    assert_eq!(in_command_zone(&s), 1, "not the opponent's");
    let back = through_end_step(&s);
    assert!(back.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(in_command_zone(&back), 2);
    let dead = play(&s, P0, &LIGHTNING_BOLT, vec![on(there)]);
    let dead = through_end_step(&dead);
    assert!(dead.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn court_of_ire_deals_two_or_seven() {
    for (monarch, life) in [(P1, 18), (P0, 13)] {
        let scenario = Scenario::new()
            .battlefield(P0, &[COURT_OF_IRE])
            .monarch(monarch);
        let s = choose_targets(&at_upkeep_of(scenario, P0), P0, vec![Target::Player(P1)]);
        assert_eq!(resolve_top(&s).player(P1).life, life);
    }
}

/// Once however many creatures attack; being the monarch matters as they
/// attack, not as the ability resolves; not for a planeswalker attacked.
#[test]
fn emberwilde_captain_punishes_an_attack_on_the_monarch() {
    let position = |monarch: PlayerId| {
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[EMBERWILDE_CAPTAIN, JACE_BELEREN])
            .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
            .hand(P1, &[SHOCK, FOREST, FOREST])
            .card_in_hand(
                P1,
                CardDefinition::instant(OracleId::new("test-usurp"), "Usurp", "{0}")
                    .spell(vec![], Effect::become_monarch(PlayerRef::Controller)),
            )
            .monarch(monarch)
            .build()
    };
    let bears = |s: &GameState| [bf(s, P1, &BEAR_CUB), bf(s, P1, &GRIZZLY_BEARS)];
    let s = position(P0);
    let s = attack(&s, P1, &bears(&s), P0);
    assert_eq!(s.stack.len(), 1);
    let usurp = s.find_in_hand_named(P1, "Usurp").unwrap();
    let s = resolve_top(&cast_from(&s, P1, usurp, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.monarch, Some(P1));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));

    let s = position(P1);
    assert!(attack(&s, P1, &bears(&s), P0).stack.is_empty());

    let s = position(P0);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let at_jace = GameAction::declare_attackers(
        P1,
        vec![AttackDeclaration {
            attacker: bears(&s)[0],
            target: AttackTarget::Planeswalker(jace),
        }],
    )
    .build();
    assert!(act(&s, at_jace).stack.is_empty());
}
