//! The List (PLST): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many permanents called `name` the player controls.
fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

// ----- Archaeomancer's Map -----------------------------------------------------------------

#[test]
fn archaeomancers_map_finds_two_basic_plains() {
    let s = Scenario::new()
        .hand(P0, &[ARCHAEOMANCERS_MAP])
        .library(P0, &[PLAINS, FOREST, PLAINS, HALLOWED_FOUNTAIN, PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &ARCHAEOMANCERS_MAP, vec![]));
    let pick = |s: &GameState, ids: Vec<ObjectId>| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: ids,
        };
        apply(s, action, &ApplyFlags::NONE)
    };
    let dual = find_in_library(&s, P0, &HALLOWED_FOUNTAIN).unwrap();
    assert!(pick(&s, vec![dual]).is_err());
    let plains: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Plains")
        .collect();
    assert!(pick(&s, plains.clone()).is_err());
    let s = pick(&s, plains[..2].to_vec()).unwrap();
    assert_eq!(s.player(P0).hand.len(), 2);
}

fn map_and_lands(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCHAEOMANCERS_MAP])
        .battlefield(P0, mine)
        .battlefield(P1, theirs)
        .hand(P0, &[ISLAND, SHOCK])
        .hand(P1, &[FOREST, RAIN_OF_TEARS])
        .mana(P1, ManaType::Black, 3)
        .build();
    play_land(&s, P1, &FOREST)
}

/// Counted after the land has entered; "you may".
#[test]
fn archaeomancers_map_catches_up_on_lands() {
    assert!(map_and_lands(&[PLAINS], &[]).stack.is_empty(), "one each");
    let s = resolve_top(&map_and_lands(&[PLAINS], &[SWAMP]));
    let no = choose(&s, P0, vec![]);
    assert!(no.find_on_battlefield(P0, &ISLAND).is_none());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![shock],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &ISLAND).unwrap()]);
    let island = bf(&s, P0, &ISLAND);
    assert!(!s.object(island).unwrap().tapped);
}

/// Checked again as it resolves.
#[test]
fn archaeomancers_map_checks_again() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCHAEOMANCERS_MAP, PLAINS])
        .battlefield(P1, &[ZURAN_ORB, SWAMP])
        .hand(P0, &[ISLAND])
        .hand(P1, &[FOREST])
        .build();
    let s = play_land(&s, P1, &FOREST);
    assert_eq!(s.stack.len(), 1);
    let orb = bf(&s, P1, &ZURAN_ORB);
    let i = ability_index(&s, orb, "Sacrifice a land");
    let swamp = sacrificing(bf(&s, P1, &SWAMP));
    let s = activate(&s, P1, orb, i, vec![], swamp).unwrap();
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Monologue Tax -----------------------------------------------------------------------

/// The second spell only, whether or not Monologue Tax saw the first.
#[test]
fn monologue_tax_collects_on_the_second_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[MONOLOGUE_TAX])
        .hand(P1, &[MEMNITE, ORNITHOPTER, SPELLBOOK])
        .battlefield(P0, &[MONOLOGUE_TAX])
        .build();
    let s = play(&s, P1, &MEMNITE, vec![]);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
    let s = resolve_stack(&cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    let s = resolve_stack(&cast(&s, P1, &SPELLBOOK, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

#[test]
fn monologue_tax_ignores_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MONOLOGUE_TAX])
        .hand(P0, &[MEMNITE, ORNITHOPTER])
        .build();
    let s = play(&play(&s, P0, &MEMNITE, vec![]), P0, &ORNITHOPTER, vec![]);
    assert!(s.stack.is_empty());
}

// ----- Promise of Loyalty ------------------------------------------------------------------

/// Each player keeps one, with a vow counter. The opponent's can't attack
/// you or your planeswalkers.
#[test]
fn promise_of_loyalty_leaves_one_sworn_creature_each() {
    let vow = CounterKind::Named("vow".into());
    let s = Scenario::new()
        .hand(P0, &[PROMISE_OF_LOYALTY])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, KARN_SCION_OF_URZA])
        .battlefield(P1, &[HILL_GIANT, ELITE_VANGUARD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &PROMISE_OF_LOYALTY, vec![]);
    let s = choose(&s, P0, vec![bf(&s, P0, &SERRA_ANGEL)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let none = GameAction::ChooseObjects {
        player: P1,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &ELITE_VANGUARD).is_none());
    assert_eq!(s.object(giant).unwrap().counter(&vow), 1);
    assert_eq!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().counter(&vow), 1);
    let karn = bf(&s, P0, &KARN_SCION_OF_URZA);
    let their_attack = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { player: P1 }))
        })
    };
    // Without the counter it attacks as normal, even with another one put on.
    let mut freed = s.clone();
    freed.object_mut(giant).unwrap().counters.clear();
    let freed = act(&freed, GameAction::pass(P0));
    let mut again = freed.clone();
    again
        .object_mut(giant)
        .unwrap()
        .counters
        .insert(vow.clone(), 1);
    let s = their_attack(&s);
    assert_eq!(s.turn.number, 2);
    let refused = |s: &GameState| {
        let at_karn = vec![AttackDeclaration {
            attacker: giant,
            target: AttackTarget::Planeswalker(karn),
        }];
        let action = GameAction::declare_attackers(P1, at_karn).build();
        (
            try_declare_attack(s, P1, &[giant], P0).is_err(),
            apply(s, action, &ApplyFlags::NONE).is_err(),
        )
    };
    assert_eq!(refused(&s), (true, true));
    assert_eq!(refused(&their_attack(&freed)), (false, false));
    assert_eq!(refused(&their_attack(&again)), (false, false));
    // Your own creature isn't kept from attacking the opponent.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(try_declare_attack(&s, P0, &[angel], P1).is_ok());
}

// ----- Swift Reconfiguration ---------------------------------------------------------------

/// It keeps its abilities, isn't a creature until crewed, and leaves combat.
#[test]
fn swift_reconfiguration_takes_an_attacker_out_of_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SWIFT_RECONFIGURATION])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = act(&attack(&s, P1, &[angel], P0), GameAction::pass(P1));
    let s = play(&s, P0, &SWIFT_RECONFIGURATION, vec![obj(angel)]);
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.types, [CardType::Artifact]);
    assert_eq!(c.subtypes, ["Vehicle"]);
    assert_eq!(c.colors, [Color::White]);
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.object(angel).unwrap().attacking.is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P0, &SWIFT_RECONFIGURATION).is_some());
}

/// Crew 5 makes it a creature with its own power and toughness.
#[test]
fn swift_reconfigurations_vehicle_is_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &SWIFT_RECONFIGURATION, P0, &SERRA_ANGEL)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, angel, "Crew 5");
    assert!(activate(&s, P0, angel, i, vec![], tapping(&[giant])).is_err());
    let s = resolve_top(&activate(&s, P0, angel, i, vec![], tapping(&[giant, bears])).unwrap());
    assert_eq!(pt(&s, angel), (4, 4));
    let types = &s.characteristics(angel).unwrap().types;
    assert!(types.contains(&CardType::Artifact) && types.contains(&CardType::Creature));
}

/// A Vehicle keeps its own crew ability too; a land isn't a legal target.
#[test]
fn swift_reconfiguration_on_a_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[SMUGGLERS_COPTER, FOREST])
        .hand(P0, &[SWIFT_RECONFIGURATION])
        .mana(P0, ManaType::White, 1)
        .build();
    let with = |id| {
        try_cast(
            &s,
            P0,
            &SWIFT_RECONFIGURATION,
            vec![obj(id)],
            Payment::from_pool(),
        )
    };
    assert!(with(bf(&s, P0, &FOREST)).is_err());
    let copter = bf(&s, P0, &SMUGGLERS_COPTER);
    let s = resolve_top(&with(copter).unwrap());
    let crews = s
        .abilities_of(copter)
        .iter()
        .filter(|a| matches!(a, Ability::Activated(a) if matches!(a.costs[..], [Cost::Crew(_)])))
        .count();
    assert_eq!(crews, 2);
}

/// An Equipment creature stops being an Equipment as it becomes a Vehicle.
#[test]
fn swift_reconfiguration_replaces_the_equipment_subtype() {
    let s = Scenario::new()
        .battlefield(P0, &[ACQUISITION_OCTOPUS])
        .attached(P0, &SWIFT_RECONFIGURATION, P0, &ACQUISITION_OCTOPUS)
        .build();
    let c = s.characteristics(bf(&s, P0, &ACQUISITION_OCTOPUS)).unwrap();
    assert_eq!(c.types, [CardType::Artifact]);
    assert_eq!(c.subtypes, ["Vehicle"]);
}

/// Rule 205.1a: a creature's creature types are gone only while it isn't a
/// creature.
#[test]
fn swift_reconfiguration_gives_creature_types_back_when_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, CRAW_WURM])
        .attached(P0, &SWIFT_RECONFIGURATION, P0, &SERRA_ANGEL)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let wurm = bf(&s, P0, &CRAW_WURM);
    let subtypes = |s: &GameState| s.characteristics(angel).unwrap().subtypes.clone();
    assert_eq!(subtypes(&s), ["Vehicle"]);
    let i = ability_index(&s, angel, "Crew 5");
    let s = resolve_top(&activate(&s, P0, angel, i, vec![], tapping(&[wurm])).unwrap());
    let now = subtypes(&s);
    assert!(now.contains(&"Angel".to_string()) && now.contains(&"Vehicle".to_string()));
}

// ----- Excavation Technique ----------------------------------------------------------------

/// Excavation Technique: a nonland permanent; its controller gets two
/// Treasures even if it isn't destroyed. Demonstrated, the opponent destroys
/// one too.
#[test]
fn excavation_technique_pays_the_controller() {
    let s = pool_for(Scenario::new(), P0, "{3}{W}")
        .hand(P0, &[EXCAVATION_TECHNIQUE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, DARKSTEEL_AXE, FOREST])
        .build();
    let on = |p, card: &OracleId| obj(bf(&s, p, card));
    let land = vec![on(P1, &FOREST)];
    let pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &EXCAVATION_TECHNIQUE, land, pool()).is_err());
    let t = play(&s, P0, &EXCAVATION_TECHNIQUE, vec![on(P1, &HILL_GIANT)]);
    let alone = resolve_stack(&option(&t, P0, 0));
    assert!(alone.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(count_named(&alone, P1, "Treasure Token"), 2);
    assert_eq!(count_named(&alone, P0, "Treasure Token"), 0);
    let t = choose_targets(&option(&t, P0, 1), P0, vec![on(P1, &DARKSTEEL_AXE)]);
    let t = resolve_stack(&choose_targets(&t, P1, vec![on(P0, &GRIZZLY_BEARS)]));
    bf(&t, P1, &DARKSTEEL_AXE);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(count_named(&t, P1, "Treasure Token"), 4);
    assert_eq!(count_named(&t, P0, "Treasure Token"), 2);
}

// ----- Nils, Discipline Enforcer -------------------------------------------------------------

/// Nils: at your end step a +1/+1 counter on up to one target creature of
/// each player.
#[test]
fn nils_puts_a_counter_on_a_creature_of_each_player() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[NILS_DISCIPLINE_ENFORCER])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let nils = bf(&s, P0, &NILS_DISCIPLINE_ENFORCER);
    let (cub, bears) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
    let s = advance_until(&s, |s| s.pending.is_some());
    let choosing = |targets: Vec<Target>| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(choosing(vec![obj(cub), obj(bears)]).is_err());
    assert!(choosing(vec![]).is_ok());
    assert!(choosing(vec![obj(bears)]).is_ok());
    let s = resolve_top(&choosing(vec![obj(nils), obj(cub)]).unwrap());
    let plus = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!([nils, cub, bears].map(plus), [1, 1, 0]);
}

/// Nils: each attacker with counters costs its own number of them, all
/// kinds counted, to attack Nils's controller or their planeswalkers.
#[test]
fn nils_taxes_each_attacker_by_its_counters() {
    let at = |lands: usize| {
        let mut on_p1 = vec![BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT];
        on_p1.extend(vec![FOREST; lands]);
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NILS_DISCIPLINE_ENFORCER])
            .permanent(P0, test_jace())
            .battlefield(P1, &on_p1)
            .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
            .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("charge".into()), 1)
            .build()
    };
    let s = at(3);
    let [cub, bears, giant] = [&BEAR_CUB, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P1, c));
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let jace = *s
        .battlefield
        .iter()
        .find(|id| {
            s.object(**id)
                .unwrap()
                .card
                .has_type(CardType::Planeswalker)
        })
        .unwrap();
    let declare = |attackers: &[(ObjectId, AttackTarget)], lands: usize| {
        let attackers = attackers
            .iter()
            .map(|(attacker, target)| AttackDeclaration {
                attacker: *attacker,
                target: *target,
            })
            .collect();
        let action = GameAction::declare_attackers(P1, attackers)
            .payment(Payment::tap(&forests[..lands]))
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    let you = AttackTarget::Player(P0);
    let walker = AttackTarget::Planeswalker(jace);
    assert!(declare(&[(giant, you)], 0).is_ok());
    assert!(declare(&[(cub, you)], 0).is_err());
    assert!(declare(&[(cub, you)], 1).is_ok());
    assert!(declare(&[(bears, walker)], 1).is_err());
    assert!(declare(&[(bears, walker)], 2).is_ok());
    assert!(declare(&[(bears, you), (cub, walker), (giant, you)], 2).is_err());
    assert!(declare(&[(bears, you), (cub, walker), (giant, you)], 3).is_ok());
}

/// How many of the player's permanents have that name.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn swing(s: &GameState, attackers: &[&OracleId]) -> GameState {
    let ids: Vec<ObjectId> = attackers.iter().map(|a| bf(s, P0, a)).collect();
    attack(s, P0, &ids, P1)
}

// ----- Akroma's Will -----

fn will() -> GameState {
    Scenario::new()
        .hand(P0, &[AKROMAS_WILL, SHOCK])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build()
}

#[test]
fn akromas_will_gives_your_creatures_one_modes_abilities() {
    let first = [Keyword::Flying, Keyword::Vigilance, Keyword::DoubleStrike];
    let second = [Keyword::Lifelink, Keyword::Indestructible];
    for mode in [0, 1] {
        let s = will();
        let (cub, bears) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
        let from_pool = Payment::from_pool();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &AKROMAS_WILL,
            vec![],
            from_pool,
            Some(mode),
        ));
        for k in first {
            assert_eq!(s.has_keyword(cub, k), mode == 0, "{k:?}");
            assert!(!s.has_keyword(bears, k));
        }
        for k in second {
            assert_eq!(s.has_keyword(cub, k), mode == 1, "{k:?}");
            assert!(!s.has_keyword(bears, k));
        }
        // Protection from each color: a red spell can't target it.
        let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
        let shock = |t| {
            try_cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Object(t)],
                Payment::from_pool(),
            )
        };
        assert_eq!(shock(cub).is_err(), mode == 1);
        assert!(shock(bears).is_ok());
    }
}

/// With no commander, both modes can't be chosen.
#[test]
fn akromas_will_chooses_both_only_with_a_commander() {
    let s = will();
    let card = s.find_in_hand(P0, &AKROMAS_WILL).unwrap();
    let both = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .payment(Payment::from_pool())
        .build();
    let refused = apply(&s, both, &ApplyFlags::NONE).unwrap_err().to_string();
    assert!(refused.contains("mode"), "{refused}");
}

// ----- Alharu, Solemn Ritualist -----

#[test]
fn alharu_puts_counters_on_up_to_two_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ALHARU_SOLEMN_RITUALIST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let (cub, bears) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &ALHARU_SOLEMN_RITUALIST, vec![]);
    let alharu = bf(&s, P0, &ALHARU_SOLEMN_RITUALIST);
    let choose = |targets| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(choose(vec![Target::Object(alharu)]).is_err(), "other");
    assert!(choose(vec![]).is_ok(), "up to two");
    let s = choose(vec![Target::Object(cub), Target::Object(bears)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, cub), (3, 3));
    assert_eq!(pt(&s, bears), (3, 3));
}

/// One Spirit for each nontoken creature with a counter, however many
/// counters, Alharu among them, all dying together; none for the others.
#[test]
fn alharu_makes_a_spirit_for_each_creature_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[WRATH_OF_GOD])
        .battlefield(P0, &[ALHARU_SOLEMN_RITUALIST, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &ALHARU_SOLEMN_RITUALIST, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_stack(&play(&s, P0, &WRATH_OF_GOD, vec![]));
    assert_eq!(named(&s, P0, "Spirit Token"), 2);
    assert_eq!(named(&s, P1, "Spirit Token"), 0);
}

// ----- Kangee's Lieutenant -----

#[test]
fn kangees_lieutenant_pumps_the_attackers_with_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KANGEES_LIEUTENANT, STORM_CROW, BEAR_CUB, SERRA_ANGEL])
        .build();
    let s = swing(&s, &[&KANGEES_LIEUTENANT, &STORM_CROW, &BEAR_CUB]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &KANGEES_LIEUTENANT)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &STORM_CROW)), (2, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2), "no flying");
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (4, 4), "not attacking");
}

// ----- Keeper of the Accord -----

/// Advances from `active`'s main phase to their end step's first priority.
fn keeper_at_end(active: PlayerId, theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(active)
        .battlefield(P0, &[KEEPER_OF_THE_ACCORD, PLAINS])
        .battlefield(P1, theirs)
        .library(P0, &[TUNDRA, FOREST, PLAINS])
        .build();
    advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some())
}

#[test]
fn keeper_of_the_accord_catches_up_at_an_opponents_end_step() {
    let more = [GRIZZLY_BEARS, HILL_GIANT, FOREST, ISLAND];
    let s = keeper_at_end(P1, &more);
    assert_eq!(s.stack.len(), 2);
    let mut s = resolve_top(&s);
    if s.pending.is_none() {
        assert_eq!(named(&s, P0, "Soldier Token"), 1);
        s = resolve_top(&s);
    }
    // "You may search".
    let declined = resolve_stack(&option(&s, P0, 0));
    assert_eq!(declined.find_all_on_battlefield(P0, &PLAINS).len(), 1);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending);
    };
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    assert_eq!(candidates, [plains], "a basic Plains, not Tundra");
    let s = resolve_stack(&choose(&s, P0, vec![plains]));
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    assert_eq!(lands.len(), 2);
    assert!(lands.iter().any(|l| s.object(*l).unwrap().tapped));
    assert_eq!(named(&s, P0, "Soldier Token"), 1);
}

#[test]
fn keeper_of_the_accord_triggers_only_when_behind_on_an_opponents_turn() {
    let equal = [GRIZZLY_BEARS, FOREST];
    assert!(keeper_at_end(P1, &equal).stack.is_empty());
    let more = [GRIZZLY_BEARS, HILL_GIANT, FOREST, ISLAND];
    assert!(keeper_at_end(P0, &more).stack.is_empty(), "your end step");
    let lands = [GRIZZLY_BEARS, FOREST, ISLAND];
    assert_eq!(keeper_at_end(P1, &lands).stack.len(), 1);
}

/// Rule 603.4: checked again as it resolves.
#[test]
fn keeper_of_the_accord_checks_again_as_it_resolves() {
    let s = keeper_at_end(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST]);
    assert_eq!(s.stack.len(), 1);
    let s = Scenario::new()
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P1, &SHOCK, vec![Target::Object(bears)]);
    let s = resolve_stack(&s);
    assert_eq!(named(&s, P0, "Soldier Token"), 0);
}

// ----- Keleth, Sunmane Familiar -----

#[test]
fn keleth_does_nothing_for_an_attacker_that_isnt_a_commander() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KELETH_SUNMANE_FAMILIAR, BEAR_CUB])
        .build();
    let s = swing(&s, &[&KELETH_SUNMANE_FAMILIAR, &BEAR_CUB]);
    assert!(s.stack.is_empty());
}

// ----- Kinsbaile Courier -----

#[test]
fn kinsbaile_courier_puts_a_counter_on_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[KINSBAILE_COURIER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &KINSBAILE_COURIER, vec![]);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
}

// ----- Prava of the Steel Legion -----

#[test]
fn prava_pumps_your_creature_tokens_on_your_turn() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[PRAVA_OF_THE_STEEL_LEGION])
            .mana(P0, ManaType::White, 4)
            .build();
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let s = use_ability(&s, P0, &PRAVA_OF_THE_STEEL_LEGION, "{3}{W}", vec![]).unwrap();
        let s = resolve_top(&s);
        let soldier = s
            .permanents()
            .find(|o| o.card.name == "Soldier Token")
            .unwrap()
            .id;
        let expected = if active == P0 { (2, 5) } else { (1, 1) };
        assert_eq!(pt(&s, soldier), expected);
        let prava = bf(&s, P0, &PRAVA_OF_THE_STEEL_LEGION);
        assert_eq!(pt(&s, prava), (1, 4), "not a token");
    }
}

// ----- Soul of Eternity -----

/// Its power and toughness are your life total, in every zone.
#[test]
fn soul_of_eternity_is_as_big_as_your_life_total() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[SOUL_OF_ETERNITY])
        .graveyard(P1, &[SOUL_OF_ETERNITY])
        .life(P1, 13)
        .mana(P0, ManaType::Red, 1)
        .build();
    let soul = bf(&s, P0, &SOUL_OF_ETERNITY);
    assert_eq!(pt(&s, soul), (20, 20));
    let card = s.find_in_graveyard(P1, &SOUL_OF_ETERNITY).unwrap();
    assert_eq!(s.characteristics(card).unwrap().power, Some(13));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(pt(&s, soul), (18, 18));
}

// ----- Akroma, Vision of Ixidor -----

/// +1/+1 for each listed keyword a creature has as the ability resolves,
/// once however many protections it has; every player's combat; not Akroma,
/// nor an opponent's creatures.
#[test]
fn akroma_counts_each_keyword_once() {
    let cards = [
        AKROMA_VISION_OF_IXIDOR,
        SERRA_ANGEL,
        WHITE_KNIGHT,
        KNIGHT_OF_GRACE,
        MALCOLM_KEEN_EYED_NAVIGATOR,
        GRIZZLY_BEARS,
    ];
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &cards)
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        let s = resolve_top(&s);
        let sizes = cards.each_ref().map(|c| pt(&s, bf(&s, P0, c)));
        // Flying and vigilance; first strike and protection from black;
        // first strike and hexproof from black (Knight of Grace's own bonus
        // needs a black permanent); flying and partner; none.
        assert_eq!(sizes, [(6, 6), (6, 6), (4, 4), (4, 4), (4, 4), (2, 2)]);
        assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (4, 4));
    }
}

// ----- Ardenn, Intrepid Archaeologist -----

fn ardenn_targets(s: &GameState, target: Target) -> GameState {
    let s = advance_until(s, |s| s.turn.step == Step::BeginningOfCombat);
    resolve_top(&choose_targets(&s, P0, vec![target]))
}

/// Auras and Equipment you control go to the target together, an
/// opponent's creature included; you may choose none.
#[test]
fn ardenn_moves_auras_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDENN_INTREPID_ARCHAEOLOGIST, BONESPLITTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &HOLY_STRENGTH, P0, &ARDENN_INTREPID_ARCHAEOLOGIST)
        .attached(P1, &PACIFISM, P0, &ARDENN_INTREPID_ARCHAEOLOGIST)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mine = [&BONESPLITTER, &HOLY_STRENGTH].map(|c| bf(&s, P0, c));
    let s = ardenn_targets(&s, Target::Object(bears));
    let pacifism = bf(&s, P1, &PACIFISM);
    let pick = GameAction::ChooseObjects {
        player: P0,
        objects: vec![pacifism],
    };
    assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    let none = choose(&s, P0, vec![]);
    assert_eq!(pt(&none, bears), (2, 2));
    let s = choose(&s, P0, mine.to_vec());
    assert_eq!(pt(&s, bears), (5, 4));
    assert!(
        mine.iter()
            .all(|a| s.object(*a).unwrap().attached_to == Some(bears))
    );
}

/// A Curse can change players; what can't enchant a player stays put.
#[test]
fn ardenn_moves_a_curse_to_another_player() {
    let s = Scenario::new()
        .battlefield(P0, &[ARDENN_INTREPID_ARCHAEOLOGIST])
        .attached(P0, &HOLY_STRENGTH, P0, &ARDENN_INTREPID_ARCHAEOLOGIST)
        .hand(P0, &[CURSE_OF_DEATHS_HOLD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = play(&s, P0, &CURSE_OF_DEATHS_HOLD, vec![Target::Player(P0)]);
    let ardenn = bf(&s, P0, &ARDENN_INTREPID_ARCHAEOLOGIST);
    assert_eq!(pt(&s, ardenn), (2, 3));
    let both = [&HOLY_STRENGTH, &CURSE_OF_DEATHS_HOLD].map(|c| bf(&s, P0, c));
    let s = choose(&ardenn_targets(&s, Target::Player(P1)), P0, both.to_vec());
    assert_eq!(pt(&s, ardenn), (3, 4));
    let on = both.map(|a| s.object(a).unwrap().clone());
    assert_eq!(on[0].attached_to, Some(ardenn));
    assert_eq!(on[1].attached_to_player, Some(P1));
}

// ----- Benevolent Blessing -----

/// Protection from white keeps your white Aura and your colorless Equipment
/// already there, and itself, but not an opponent's Aura; nothing white can
/// enchant the creature later.
#[test]
fn benevolent_blessing_keeps_your_auras() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[BENEVOLENT_BLESSING, HOLY_STRENGTH])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &BENEVOLENT_BLESSING, vec![Target::Object(bears)]);
    let white = Color::ALL.iter().position(|c| *c == Color::White).unwrap();
    let s = option(&s, P0, white);
    for card in [&BENEVOLENT_BLESSING, &HOLY_STRENGTH, &BONESPLITTER] {
        assert_eq!(s.object(bf(&s, P0, card)).unwrap().attached_to, Some(bears));
    }
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    let again = try_cast(
        &s,
        P0,
        &HOLY_STRENGTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert!(again.is_err());
}

#[test]
fn court_of_grace_sends_a_spirit_or_an_angel() {
    for (monarch, tokens) in [(P1, (1, 0)), (P0, (0, 1))] {
        let scenario = Scenario::new()
            .battlefield(P0, &[COURT_OF_GRACE])
            .monarch(monarch);
        let s = resolve_top(&at_upkeep_of(scenario, P0));
        let made = (named(&s, P0, "Spirit Token"), named(&s, P0, "Angel Token"));
        assert_eq!(made, tokens);
    }
}

/// Skyhunter Strike Force: its own melee; the others' only while you control
/// a commander.
#[test]
fn skyhunter_strike_force_leads_a_melee() {
    for lieutenant in [false, true] {
        let force = match lieutenant {
            true => with_commanders(&SKYHUNTER_STRIKE_FORCE),
            false => cards::card(&SKYHUNTER_STRIKE_FORCE).unwrap(),
        };
        let s = Scenario::new()
            .permanent(P0, force)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .step(Step::DeclareAttackers)
            .build();
        let (force, bears) = (
            bf(&s, P0, &SKYHUNTER_STRIKE_FORCE),
            bf(&s, P0, &GRIZZLY_BEARS),
        );
        let s = resolve_stack(&attack(&s, P0, &[force, bears], P1));
        assert_eq!(pt(&s, force), (3, 3));
        assert_eq!(pt(&s, bears), if lieutenant { (3, 3) } else { (2, 2) });
    }
}
