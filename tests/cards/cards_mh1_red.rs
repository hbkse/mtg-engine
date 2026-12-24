//! Modern Horizons (mh1): the red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves until the stack is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn rich(scenario: Scenario) -> Scenario {
    plenty(scenario, P0)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Alpine Guide: the Mountain found needn't be basic, and enters tapped.
#[test]
fn alpine_guide_finds_a_mountain() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ALPINE_GUIDE])
        .library(P0, &[FOREST, STOMPING_GROUND, MOUNTAIN])
        .build();
    let s = settle(&play(&s, P0, &ALPINE_GUIDE, vec![]));
    let s = option(&s, P0, 1);
    let ground = find_in_library(&s, P0, &STOMPING_GROUND).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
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
    let s = choose(&s, P0, vec![ground]);
    // Its own "pay 2 life", declined or not, changes nothing: it's put onto
    // the battlefield tapped.
    let s = option(&s, P0, 0);
    assert!(s.object(bf(&s, P0, &STOMPING_GROUND)).unwrap().tapped);
}

/// Alpine Guide: it must attack, and leaving costs a Mountain, whoever's
/// spell made it leave.
#[test]
fn alpine_guide_attacks_and_takes_a_mountain_along() {
    let s = Scenario::new()
        .battlefield(P0, &[ALPINE_GUIDE, MOUNTAIN, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = rich(Scenario::new())
        .battlefield(P0, &[ALPINE_GUIDE, MOUNTAIN, FOREST])
        .hand(P0, &[UNSUMMON])
        .build();
    let guide = Target::Object(bf(&s, P0, &ALPINE_GUIDE));
    let s = settle(&play(&s, P0, &UNSUMMON, vec![guide]));
    assert!(s.find_in_hand(P0, &ALPINE_GUIDE).is_some());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Aria of Flame: 10 life to the opponent, then a growing amount of damage,
/// before the spell that triggered it resolves.
#[test]
fn aria_of_flame_grows() {
    let s = rich(Scenario::new())
        .hand(P0, &[ARIA_OF_FLAME, SHOCK, SHOCK])
        .build();
    let s = settle(&play(&s, P0, &ARIA_OF_FLAME, vec![]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 30));
    let shot = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shot = choose_targets(&shot, P0, vec![Target::Player(P1)]);
    // The trigger is above the Shock.
    assert_eq!(resolve_top(&shot).player(P1).life, 29);
    let shoot = |s: &GameState| {
        let s = cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        settle(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    };
    // 30 - 1 - 2, then - 2 - 2.
    assert_eq!(shoot(&shoot(&s)).player(P1).life, 23);
}

/// Aria of Flame: gone before its trigger resolves, it deals damage for the
/// counters it had.
#[test]
fn aria_of_flame_uses_the_counters_it_had() {
    let s = rich(Scenario::new())
        .battlefield(P0, &[ARIA_OF_FLAME])
        .counters(P0, &ARIA_OF_FLAME, CounterKind::Named("verse".into()), 3)
        .hand(P0, &[SHOCK, DISENCHANT])
        .build();
    let aria = bf(&s, P0, &ARIA_OF_FLAME);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // Disenchant in response: its own trigger resolves first, for 4.
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aria)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    // Disenchant, then the first trigger: still 4.
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 12);
}

/// Bladeback Sliver: only with no cards in hand, and for each Sliver.
#[test]
fn bladeback_sliver_is_hellbent() {
    let board = || Scenario::new().battlefield(P0, &[BLADEBACK_SLIVER, METALLIC_SLIVER]);
    let s = board().build();
    let sliver = bf(&s, P0, &METALLIC_SLIVER);
    let s = use_ability(
        &s,
        P0,
        &METALLIC_SLIVER,
        "deals 1 damage",
        vec![Target::Player(P1)],
    )
    .unwrap();
    assert!(s.object(sliver).unwrap().tapped);
    assert_eq!(settle(&s).player(P1).life, 19);
    let s = board().hand(P0, &[FOREST]).build();
    let abilities = &s.characteristics(bf(&s, P0, &BLADEBACK_SLIVER)).unwrap();
    assert!(
        !abilities
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Bogardan Dragonheart: a 4/4 Dragon with flying and haste until end of
/// turn, no longer a Human; it can't sacrifice itself.
#[test]
fn bogardan_dragonheart_becomes_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGARDAN_DRAGONHEART, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let heart = bf(&s, P0, &BOGARDAN_DRAGONHEART);
    let i = ability_index(&s, heart, "becomes a Dragon");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, heart, i, vec![], sacrificing(heart)).is_err());
    let s = settle(&activate(&s, P0, heart, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(pt(&s, heart), (4, 4));
    let c = s.characteristics(heart).unwrap();
    assert_eq!(c.subtypes, vec!["Dragon".to_string()]);
    assert!(s.has_keyword(heart, Keyword::Flying) && s.has_keyword(heart, Keyword::Haste));
    ability_index(&s, heart, "becomes a Dragon");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, heart), (2, 2));
}

/// Cleaving Sliver: your Slivers only, itself included.
#[test]
fn cleaving_sliver_pumps_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEAVING_SLIVER, METALLIC_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[METALLIC_SLIVER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &CLEAVING_SLIVER)), (4, 2));
    assert_eq!(pt(&s, bf(&s, P0, &METALLIC_SLIVER)), (3, 1));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &METALLIC_SLIVER)), (1, 1));
}

/// Fists of Flame: counts the card it draws and those before it; the bonus
/// is fixed as it resolves.
#[test]
fn fists_of_flame_counts_cards_drawn() {
    let s = rich(Scenario::new())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DIVINATION, FISTS_OF_FLAME, DIVINATION])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &DIVINATION, vec![]);
    let s = play(&s, P0, &FISTS_OF_FLAME, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (5, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert_eq!(pt(&s, bears), (5, 2));
}

fn pitching(card: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    }
}

/// Force of Rage: free only on another player's turn, for a red card; the
/// tokens stay until its controller's next upkeep.
#[test]
fn force_of_rage_pitched_on_the_opponents_turn() {
    let board = || {
        Scenario::new()
            .turn(3)
            .hand(P0, &[FORCE_OF_RAGE, SHOCK, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    };
    let s = board().build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(try_cast(&s, P0, &FORCE_OF_RAGE, vec![], pitching(shock)).is_err());

    let s = board().active_player(P1).build();
    let s = act(&s, GameAction::pass(P1));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast(&s, P0, &FORCE_OF_RAGE, vec![], pitching(bears)).is_err());
    let s = cast(&s, P0, &FORCE_OF_RAGE, vec![], pitching(shock));
    let s = settle(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(named(&s, P0, "Elemental Token"), 2);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Elemental Token")
        .unwrap()
        .id;
    assert_eq!(pt(&s, token), (3, 1));
    assert!(s.has_keyword(token, Keyword::Trample) && s.has_keyword(token, Keyword::Haste));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(named(&s, P0, "Elemental Token"), 2);
    assert_eq!(named(&settle(&s), P0, "Elemental Token"), 0);
}

/// Force of Rage cast on its controller's own turn, in the main phase: the
/// tokens last a whole turn cycle.
#[test]
fn force_of_rage_on_your_own_turn() {
    let s = rich(Scenario::new()).hand(P0, &[FORCE_OF_RAGE]).build();
    let s = play(&s, P0, &FORCE_OF_RAGE, vec![]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert_eq!(named(&s, P0, "Elemental Token"), 2);
    let s = settle(&to_upkeep_trigger(&s));
    assert_eq!(named(&s, P0, "Elemental Token"), 0);
}

/// Geomancer's Gambit: the land's controller may search, untapped, and you
/// draw either way, also when the land wasn't destroyed.
#[test]
fn geomancers_gambit_replaces_the_land() {
    for (land, destroyed) in [(FOREST, true), (DARKSTEEL_CITADEL, false)] {
        for accept in [0, 1] {
            let s = plenty(Scenario::new(), P0)
                .unknown_library(P0, 3)
                .hand(P0, &[GEOMANCERS_GAMBIT])
                .battlefield(P1, std::slice::from_ref(&land))
                .library(P1, &[ISLAND, GRIZZLY_BEARS])
                .build();
            let target = Target::Object(bf(&s, P1, &land));
            let s = play(&s, P0, &GEOMANCERS_GAMBIT, vec![target]);
            assert_eq!(s.find_on_battlefield(P1, &land).is_none(), destroyed);
            let mut s = option(&s, P1, accept);
            if accept == 1 {
                let island = find_in_library(&s, P1, &ISLAND).unwrap();
                s = choose(&s, P1, vec![island]);
                assert!(!s.object(bf(&s, P1, &ISLAND)).unwrap().tapped);
            } else {
                assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
            }
            assert_eq!(s.player(P0).hand.len(), 1);
        }
    }
}

/// Goblin Engineer: puts an artifact into the graveyard, and returns one of
/// mana value 3 or less, never the one sacrificed.
#[test]
fn goblin_engineer_welds() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GOBLIN_ENGINEER])
        .library(P0, &[FOREST, SOLEMN_SIMULACRUM])
        .build();
    let s = option(&settle(&play(&s, P0, &GOBLIN_ENGINEER, vec![])), P0, 1);
    let found = find_in_library(&s, P0, &SOLEMN_SIMULACRUM).unwrap();
    let s = choose(&s, P0, vec![found]);
    assert!(s.find_in_graveyard(P0, &SOLEMN_SIMULACRUM).is_some());

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GOBLIN_ENGINEER, ORNITHOPTER])
        .graveyard(P0, &[SOLEMN_SIMULACRUM, MIND_STONE])
        .build();
    let engineer = bf(&s, P0, &GOBLIN_ENGINEER);
    let i = ability_index(&s, engineer, "Sacrifice an artifact");
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let go = |target: ObjectId| {
        activate(
            &s,
            P0,
            engineer,
            i,
            vec![Target::Object(target)],
            sacrificing(thopter),
        )
    };
    // Mana value 4; the artifact to be sacrificed isn't there yet.
    assert!(go(s.find_in_graveyard(P0, &SOLEMN_SIMULACRUM).unwrap()).is_err());
    assert!(go(thopter).is_err());
    let s = settle(&go(s.find_in_graveyard(P0, &MIND_STONE).unwrap()).unwrap());
    assert!(!s.object(bf(&s, P0, &MIND_STONE)).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
}

/// Goblin War Party: entwined, its new Goblins get the bonus too.
#[test]
fn goblin_war_party_entwined() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GOBLIN_WAR_PARTY, GOBLIN_WAR_PARTY])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &GOBLIN_WAR_PARTY,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(named(&one, P0, "Goblin Token"), 3);
    assert_eq!(pt(&one, bears), (2, 2));
    let party = s.find_in_hand(P0, &GOBLIN_WAR_PARTY).unwrap();
    let both = resolve_top(&act(
        &s,
        GameAction::cast(P0, party)
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    ));
    let goblins: Vec<ObjectId> = both
        .permanents()
        .filter(|o| o.card.name == "Goblin Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(goblins.len(), 3);
    for g in goblins {
        assert_eq!(pt(&both, g), (2, 2));
        assert!(both.has_keyword(g, Keyword::Haste));
    }
    assert_eq!(pt(&both, bears), (3, 3));
}

/// Hollowhead Sliver: any Sliver you control can rummage.
#[test]
fn hollowhead_sliver_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[HOLLOWHEAD_SLIVER, METALLIC_SLIVER])
        .hand(P0, &[FOREST])
        .library(P0, &[SHOCK])
        .build();
    let sliver = bf(&s, P0, &METALLIC_SLIVER);
    let i = ability_index(&s, sliver, "Discard a card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, sliver, i, vec![], Payment::default()).is_err());
    let s = settle(&activate(&s, P0, sliver, i, vec![], paid).unwrap());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Igneous Elemental: {2} less, once, with land cards in your graveyard,
/// and 2 damage only if you want it.
#[test]
fn igneous_elemental_discount_and_damage() {
    let board = |grave: &[OracleId]| {
        pool_for(Scenario::new(), P0, "{2}{R}{R}")
            .hand(P0, &[IGNEOUS_ELEMENTAL])
            .graveyard(P0, grave)
            .graveyard(P1, &[FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build()
    };
    let go = |s: &GameState| try_cast(s, P0, &IGNEOUS_ELEMENTAL, vec![], Payment::from_pool());
    assert!(go(&board(&[SHOCK])).is_err());
    let s = go(&board(&[FOREST, FOREST])).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).is_some());
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Magmatic Sinkhole: delve pays for its generic mana only.
#[test]
fn magmatic_sinkhole_delves() {
    let s = pool_for(Scenario::new(), P0, "{R}")
        .hand(P0, &[MAGMATIC_SINKHOLE])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .permanent(P1, test_jace())
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let grave = s.player(P0).graveyard.to_vec();
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let paid = |n: usize| Payment {
        additional: vec![AdditionalCost::Delve(grave[..n].to_vec())],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &MAGMATIC_SINKHOLE, vec![angel], paid(4)).is_err());
    assert!(try_cast(&s, P0, &MAGMATIC_SINKHOLE, vec![angel], paid(6)).is_err());
    let s = resolve_top(&cast(&s, P0, &MAGMATIC_SINKHOLE, vec![angel], paid(5)));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Orcish Hellraiser: unpaid echo sacrifices it, and its death deals 2.
#[test]
fn orcish_hellraiser_echo_and_death() {
    let s = rich(Scenario::new())
        .hand(P0, &[ORCISH_HELLRAISER])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let s = play(&s, P0, &ORCISH_HELLRAISER, vec![]);
    let s = resolve_top(&to_upkeep_trigger(&s));
    let mountain = bf(&s, P0, &MOUNTAIN);
    let paid = settle(&pay(&s, P0, Some(Payment::tap(&[mountain]))));
    assert!(paid.find_on_battlefield(P0, &ORCISH_HELLRAISER).is_some());
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &ORCISH_HELLRAISER).is_some());
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

/// Ore-Scale Guardian: {1} less for each land card, never below its red.
#[test]
fn ore_scale_guardian_discount() {
    let board = |lands: usize| {
        pool_for(Scenario::new(), P0, "{R}{R}")
            .hand(P0, &[ORE_SCALE_GUARDIAN])
            .graveyard(P0, &vec![FOREST; lands])
            .build()
    };
    let go = |s: &GameState| try_cast(s, P0, &ORE_SCALE_GUARDIAN, vec![], Payment::from_pool());
    assert!(go(&board(4)).is_err());
    assert!(go(&board(5)).is_ok());
    let s = resolve_top(&go(&board(7)).unwrap());
    let dragon = bf(&s, P0, &ORE_SCALE_GUARDIAN);
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Haste));
}

/// Pashalik Mons: sees itself and your other Goblins die, once each, but
/// not the opponent's.
#[test]
fn pashalik_mons_pings_for_each_goblin() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PASHALIK_MONS, RAGING_GOBLIN, GRIZZLY_BEARS])
        .battlefield(P1, &[RAGING_GOBLIN])
        .hand(P0, &[PYROCLASM])
        .build();
    let mut s = play(&s, P0, &PYROCLASM, vec![]);
    let mut triggers = 0;
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        triggers += 1;
    }
    assert_eq!(triggers, 2);
    assert_eq!(settle(&s).player(P1).life, 18);
}

/// Pashalik Mons may be sacrificed to its own ability.
#[test]
fn pashalik_mons_sacrifices_itself() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PASHALIK_MONS])
        .build();
    let mons = bf(&s, P0, &PASHALIK_MONS);
    let i = ability_index(&s, mons, "Sacrifice a Goblin");
    let s = activate(&s, P0, mons, i, vec![], sacrificing(mons)).unwrap();
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(named(&s, P0, "Goblin Token"), 2);
}

/// Planebound Accomplice: the planeswalker goes at the next end step even
/// if the Accomplice has left; declining makes no such trigger.
#[test]
fn planebound_accomplice_lends_a_planeswalker() {
    let s = rich(Scenario::new())
        .battlefield(P0, &[PLANEBOUND_ACCOMPLICE])
        .card_in_hand(P0, test_jace())
        .hand(P0, &[SHOCK, GRIZZLY_BEARS, SHOCK])
        .build();
    let jace = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == test_jace().name)
        .unwrap();
    let s = settle(&use_ability(&s, P0, &PLANEBOUND_ACCOMPLICE, "{R}", vec![]).unwrap());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let name = test_jace().name;
    let none = choose(&s, P0, vec![]);
    let none = advance_until(&none, |s| s.turn.step == Step::End);
    assert!(none.stack.is_empty());
    let s = choose(&s, P0, vec![jace]);
    assert_eq!(named(&s, P0, &name), 1);
    let accomplice = Target::Object(bf(&s, P0, &PLANEBOUND_ACCOMPLICE));
    let s = play(&s, P0, &SHOCK, vec![accomplice]);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(named(&s, P0, &name), 1);
    assert_eq!(named(&through_end_step(&s), P0, &name), 0);
}

/// Pyrophobia: also a creature that becomes a Coward later this turn can't
/// block.
#[test]
fn pyrophobia_stops_later_cowards() {
    let coward = || {
        CardDefinition::creature(
            OracleId::new("test-coward"),
            "Test Coward",
            "{1}",
            &["Coward"],
            1,
            1,
        )
    };
    let s = rich(Scenario::new())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, RAGING_GOBLIN])
        .permanent(P1, coward())
        .hand(P0, &[PYROPHOBIA])
        .build();
    let attacker = bf(&s, P0, &GRIZZLY_BEARS);
    let goblin = bf(&s, P1, &RAGING_GOBLIN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let timid = s
        .permanents()
        .find(|o| o.card.name == "Test Coward")
        .unwrap()
        .id;
    let s = play(&s, P0, &PYROPHOBIA, vec![Target::Object(angel)]);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let s = attack(&to_declare_attackers(&s), P0, &[attacker], P1);
    let s = to_declare_blockers(&s);
    let block = |b: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(timid).is_err());
    assert!(block(goblin).is_ok());
    assert!(block(angel).is_ok());
}

/// Quakefoot Cyclops: up to two creatures as it enters, one when cycled.
#[test]
fn quakefoot_cyclops_stops_blockers() {
    let board = || {
        rich(Scenario::new())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, RAGING_GOBLIN])
            .hand(P0, &[QUAKEFOOT_CYCLOPS])
            .build()
    };
    let can_block = |s: &GameState, blocker: ObjectId| {
        let attacker = bf(s, P0, &GRIZZLY_BEARS);
        let s = attack(&to_declare_attackers(s), P0, &[attacker], P1);
        let s = to_declare_blockers(&s);
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    let s = board();
    let (angel, goblin) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &RAGING_GOBLIN));
    let entered = play(&s, P0, &QUAKEFOOT_CYCLOPS, vec![]);
    let one = settle(&choose_targets(&entered, P0, vec![Target::Object(angel)]));
    assert!(!can_block(&one, angel) && can_block(&one, goblin));

    let cycled = cycle(&s, P0, &QUAKEFOOT_CYCLOPS);
    let cycled = settle(&choose_targets(&cycled, P0, vec![Target::Object(goblin)]));
    assert_eq!(cycled.player(P0).hand.len(), 1);
    assert!(can_block(&cycled, angel) && !can_block(&cycled, goblin));
}

/// Seasoned Pyromancer: an Elemental for each nonland card discarded, and
/// two cards however few were discarded.
#[test]
fn seasoned_pyromancer_discards_then_draws() {
    let after = |hand: &[OracleId], pick: &[OracleId]| {
        let s = rich(Scenario::new())
            .hand(P0, &[SEASONED_PYROMANCER])
            .hand(P0, hand)
            .build();
        let s = settle(&play(&s, P0, &SEASONED_PYROMANCER, vec![]));
        if pick.is_empty() {
            assert!(s.pending.is_none());
            return s;
        }
        let cards = pick
            .iter()
            .map(|c| s.find_in_hand(P0, c).unwrap())
            .collect();
        choose(&s, P0, cards)
    };
    let s = after(&[FOREST, SHOCK, GRIZZLY_BEARS], &[FOREST, SHOCK]);
    assert_eq!(named(&s, P0, "Elemental Token"), 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = after(&[FOREST, SHOCK, GRIZZLY_BEARS], &[GRIZZLY_BEARS, SHOCK]);
    assert_eq!(named(&s, P0, "Elemental Token"), 2);
    // One card, then none: still two drawn.
    let s = after(&[SHOCK], &[]);
    assert_eq!(named(&s, P0, "Elemental Token"), 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = after(&[], &[]);
    assert_eq!(named(&s, P0, "Elemental Token"), 0);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Seasoned Pyromancer from the graveyard, at instant speed.
#[test]
fn seasoned_pyromancer_from_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .graveyard(P0, &[SEASONED_PYROMANCER])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = activate_from_graveyard(
        &s,
        P0,
        &SEASONED_PYROMANCER,
        "Exile this card",
        Payment::from_pool(),
    );
    assert_eq!(named(&s, P0, "Elemental Token"), 2);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Shenanigans: dredge 1 mills a card instead of drawing.
#[test]
fn shenanigans_dredges() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHENANIGANS, DIVINATION])
        .battlefield(P1, &[ORNITHOPTER])
        .library(P0, &[FOREST, SHOCK, MOUNTAIN])
        .build();
    let thopter = Target::Object(bf(&s, P1, &ORNITHOPTER));
    let s = play(&s, P0, &SHENANIGANS, vec![thopter]);
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    let s = option(&play(&s, P0, &DIVINATION, vec![]), P0, 1);
    assert!(s.find_in_hand(P0, &SHENANIGANS).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Spinehorn Minotaur: cards drawn before it entered count.
#[test]
fn spinehorn_minotaur_after_two_draws() {
    let s = rich(Scenario::new())
        .hand(P0, &[DIVINATION, SPINEHORN_MINOTAUR, SPINEHORN_MINOTAUR])
        .build();
    let early = play(&s, P0, &SPINEHORN_MINOTAUR, vec![]);
    let id = bf(&early, P0, &SPINEHORN_MINOTAUR);
    assert!(!early.has_keyword(id, Keyword::DoubleStrike));
    let late = play(&s, P0, &DIVINATION, vec![]);
    let late = play(&late, P0, &SPINEHORN_MINOTAUR, vec![]);
    let id = bf(&late, P0, &SPINEHORN_MINOTAUR);
    assert!(late.has_keyword(id, Keyword::DoubleStrike));
}

/// Spiteful Sliver: a Sliver dealt lethal damage deals all of it back, once
/// for two sources at the same time.
#[test]
fn spiteful_sliver_strikes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[METALLIC_SLIVER, SPITEFUL_SLIVER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let sliver = bf(&s, P0, &METALLIC_SLIVER);
    let s = to_declare_blockers(&attack(&s, P0, &[sliver], P1));
    let blocks = [SERRA_ANGEL, GRIZZLY_BEARS]
        .iter()
        .map(|c| BlockDeclaration {
            blocker: bf(&s, P1, c),
            attacker: sliver,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(s.object(sliver).is_none_or(|o| o.zone != Zone::Battlefield));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert!(s.pending.is_none());
    assert_eq!(settle(&s).player(P1).life, 14);
}

/// Tectonic Reformation: your land cards cycle for {R}, others don't; it
/// cycles itself.
#[test]
fn tectonic_reformation_cycles_lands() {
    let s = pool_for(Scenario::new(), P0, "{R}")
        .battlefield(P0, &[TECTONIC_REFORMATION])
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .hand(P1, &[FOREST])
        .library(P0, &[SHOCK])
        .build();
    let cycles = |id: ObjectId| {
        s.characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Cycling { .. }))
    };
    assert!(!cycles(s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap()));
    assert!(!cycles(s.find_in_hand(P1, &FOREST).unwrap()));
    let s = settle(&cycle(&s, P0, &FOREST));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());

    let s = pool_for(Scenario::new(), P0, "{2}")
        .hand(P0, &[TECTONIC_REFORMATION])
        .library(P0, &[SHOCK])
        .build();
    let s = settle(&cycle(&s, P0, &TECTONIC_REFORMATION));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Throes of Chaos: cascades before it resolves, also when it's cast from
/// the graveyard with retrace.
#[test]
fn throes_of_chaos_cascades_and_retraces() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FOREST, SHOCK])
        .graveyard(P0, &[THROES_OF_CHAOS])
        .library(P0, &[MOUNTAIN, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let throes = s.find_in_graveyard(P0, &THROES_OF_CHAOS).unwrap();
    let discarding = |c: &OracleId| Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, c).unwrap())],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, throes, vec![], discarding(&SHOCK)).is_err());
    let s = cast_from(&s, P0, throes, vec![], discarding(&FOREST)).unwrap();
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &THROES_OF_CHAOS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Vengeful Devil: only once a creature has died this turn.
#[test]
fn vengeful_devil_needs_a_death() {
    let board = || Scenario::new().battlefield(P0, &[VENGEFUL_DEVIL]);
    let go = |s: &GameState| {
        use_ability(
            s,
            P0,
            &VENGEFUL_DEVIL,
            "deals 1 damage",
            vec![Target::Player(P1)],
        )
    };
    assert!(go(&board().build()).is_err());
    let s = go(&board().creature_died_this_turn(true).build()).unwrap();
    assert_eq!(settle(&s).player(P1).life, 19);
}

/// Viashino Sandsprinter goes back to hand at each end step, the
/// opponent's too, and not from the graveyard.
#[test]
fn viashino_sandsprinter_returns() {
    let s = rich(Scenario::new())
        .active_player(P1)
        .battlefield(P0, &[VIASHINO_SANDSPRINTER])
        .hand(P0, &[SHOCK])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let back = settle(&s);
    assert!(back.find_in_hand(P0, &VIASHINO_SANDSPRINTER).is_some());
}

/// Viashino Sandsprinter: killed in response, it stays in the graveyard.
#[test]
fn viashino_sandsprinter_dead_stays_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SANDSPRINTER, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let sprinter = Target::Object(bf(&s, P0, &VIASHINO_SANDSPRINTER));
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast(&s, P0, &SHOCK, vec![sprinter], Payment::tap(&[mountain]));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &VIASHINO_SANDSPRINTER).is_some());
}

/// Volatile Claws: every creature type, for creatures you control now.
#[test]
fn volatile_claws_gives_every_type() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VOLATILE_CLAWS, RAGING_GOBLIN])
        .build();
    let s = play(&s, P0, &VOLATILE_CLAWS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.characteristics(bears).unwrap().has_subtype("Dragon"));
    let s = play(&s, P0, &RAGING_GOBLIN, vec![]);
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    assert_eq!(pt(&s, goblin), (1, 1));
    assert!(!s.characteristics(goblin).unwrap().has_subtype("Dragon"));
}
