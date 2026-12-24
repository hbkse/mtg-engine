//! Behaviour tests for the blue cards whose home set is Commander Legends
//! (CMR).

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && face_name(s, o.id) == name)
        .map(|o| o.id)
        .collect()
}

/// The exiled creature's controller gets the token; "up to one": with no
/// target nobody does; a Salamander can't be the target.
#[test]
fn amphin_mutineer_trades_a_creature_for_a_salamander() {
    let s = Scenario::new()
        .hand(P0, &[AMPHIN_MUTINEER])
        .battlefield(P0, &[AMPHIN_MUTINEER])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let salamander = bf(&s, P0, &AMPHIN_MUTINEER);
    let s = play(&s, P0, &AMPHIN_MUTINEER, vec![]);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(salamander)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());

    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(dragon)]));
    exiled(&t, &SHIVAN_DRAGON);
    let tokens = named(&t, P1, "Salamander Warrior Token");
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&t, tokens[0]), (4, 3));

    let t = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(t.object(dragon).is_some());
    assert!(named(&t, P0, "Salamander Warrior Token").is_empty());
    assert!(named(&t, P1, "Salamander Warrior Token").is_empty());
}

/// It's as big as the hand, and draws as many cards as the damage dealt.
#[test]
fn body_of_knowledge_draws_that_many() {
    let s = Scenario::new()
        .battlefield(P0, &[BODY_OF_KNOWLEDGE])
        .hand(P0, &[SHOCK, FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let body = bf(&s, P0, &BODY_OF_KNOWLEDGE);
    assert_eq!(pt(&s, body), (4, 4));
    let s = play(&s, P0, &SHOCK, vec![Target::Object(body)]);
    assert_eq!(pt(&s, body), (3, 3));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, body), (5, 5));
}

/// The cascade happens first, then the target spell is countered.
#[test]
fn forceful_denial_cascades_and_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FORCEFUL_DENIAL])
        .library(P0, &[AIR_ELEMENTAL, FOREST, SHOCK, FOREST])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &FORCEFUL_DENIAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Air Elemental costs as much, so Shock is the one found.
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// The first draw of their draw step happens; each other one is a single
/// Treasure, even with two Hullbreachers.
#[test]
fn hullbreacher_turns_extra_draws_into_treasures() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[HULLBREACHER, HULLBREACHER])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[ANCESTRAL_RECALL])
        .unknown_library(P1, 8)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && s.priority == Some(P1));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(named(&s, P0, "Treasure Token").is_empty());
    let island = bf(&s, P1, &ISLAND);
    let me = vec![Target::Player(P1)];
    let s = resolve_stack(&cast(
        &s,
        P1,
        &ANCESTRAL_RECALL,
        me,
        Payment::tap(&[island]),
    ));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(named(&s, P0, "Treasure Token").len(), 3);
}

/// Your own draws are untouched.
#[test]
fn hullbreacher_leaves_your_draws_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[HULLBREACHER])
        .hand(P0, &[ANCESTRAL_RECALL])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let me = vec![Target::Player(P0)];
    let s = resolve_stack(&cast(&s, P0, &ANCESTRAL_RECALL, me, Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(named(&s, P0, "Treasure Token").is_empty());
}

/// One Treasure for all the damage dealt at once; noncombat damage counts,
/// from a Pirate that was sacrificed for it too; damage to a creature and
/// from another creature doesn't.
#[test]
fn malcolm_makes_a_treasure_when_pirates_damage_the_opponent() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MALCOLM_KEEN_EYED_NAVIGATOR,
                FANATICAL_FIREBRAND,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let malcolm = bf(&s, P0, &MALCOLM_KEEN_EYED_NAVIGATOR);
    let firebrand = bf(&s, P0, &FANATICAL_FIREBRAND);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let treasures = |s: &GameState| named(s, P0, "Treasure Token").len();

    let hit = |attackers: &[ObjectId]| {
        let t = attack(&to_declare_attackers(&s), P0, attackers, P1);
        advance_until(&t, |t| t.turn.step == Step::PostcombatMain)
    };
    assert_eq!(treasures(&hit(&[malcolm, firebrand])), 1);
    assert_eq!(treasures(&hit(&[bears])), 0);

    let ping = |target| {
        let i = ability_index(&s, firebrand, "1 damage");
        resolve_stack(&activate(&s, P0, firebrand, i, vec![target], Payment::default()).unwrap())
    };
    let t = ping(Target::Player(P1));
    assert_eq!((t.player(P1).life, treasures(&t)), (19, 1));
    assert_eq!(treasures(&ping(Target::Object(giant))), 0);
}

/// Its own entering and another Pirate's each tap a creature, which stays
/// tapped only while you control the Raiders.
#[test]
fn merchant_raiders_keeps_creatures_tapped() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_RAIDERS, FANATICAL_FIREBRAND, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL, SWAMP, SWAMP])
        .hand(P1, &[DOOM_BLADE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = play(&s, P0, &MERCHANT_RAIDERS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = play(&s, P0, &FANATICAL_FIREBRAND, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(air)]));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "not a Pirate");
    let tapped = |s: &GameState, id| s.object(id).unwrap().tapped;
    assert!(tapped(&s, giant) && tapped(&s, air));

    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(tapped(&s, giant) && tapped(&s, air));
    let raiders = bf(&s, P0, &MERCHANT_RAIDERS);
    let lands = s.find_all_on_battlefield(P1, &SWAMP);
    let blade = vec![Target::Object(raiders)];
    let s = resolve_stack(&cast(&s, P1, &DOOM_BLADE, blade, Payment::tap(&lands)));
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!tapped(&s, giant) && !tapped(&s, air));
}

/// If the Raiders are gone by the time the ability resolves, the creature is
/// tapped but untaps as normal (611.2b).
#[test]
fn merchant_raiders_gone_first_only_taps() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_RAIDERS, DOOM_BLADE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &MERCHANT_RAIDERS, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let raiders = Target::Object(bf(&s, P0, &MERCHANT_RAIDERS));
    let s = resolve_top(&play(&s, P0, &DOOM_BLADE, vec![raiders]));
    assert!(s.find_on_battlefield(P0, &MERCHANT_RAIDERS).is_none());
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(giant).unwrap().tapped);
}

/// The permanent the cascade put onto the battlefield is there to copy, one
/// from before this turn isn't; with flash.
#[test]
fn sakashimas_protege_copies_what_entered_this_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAKASHIMAS_PROTEGE])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .library(P0, &[SOL_RING, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SAKASHIMAS_PROTEGE, vec![]);
    let ring = exiled(&s, &SOL_RING);
    let s = resolve_top(&cast_from(&s, P0, ring, vec![], free()).unwrap());
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(&s);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![dragon],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let copied = choose(&s, P0, vec![ring]);
    assert_eq!(named(&copied, P0, "Sol Ring").len(), 2);
    let kept = choose(&s, P0, vec![]);
    let protege = named(&kept, P0, "Sakashima's Protege");
    assert_eq!(pt(&kept, protege[0]), (3, 1));
}

/// The opponent chooses which creature you gain control of, for good.
#[test]
fn sakashimas_will_takes_a_creature_of_the_opponents_choice() {
    let s = Scenario::new()
        .hand(P0, &[SAKASHIMAS_WILL])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS, SHIVAN_DRAGON])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let opponent = vec![Target::Player(P1)];
    let pool = Payment::from_pool();
    let s = cast_mode(&s, P0, &SAKASHIMAS_WILL, opponent, pool, Some(0));
    let s = choose(&resolve_top(&s), P1, vec![bears]);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
}

/// Each other creature you control becomes a copy until end of turn; the
/// opponent's don't. With no commander, not both modes.
#[test]
fn sakashimas_will_copies_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[SAKASHIMAS_WILL])
        .battlefield(P0, &[AIR_ELEMENTAL, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[ELVISH_WARRIOR])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let air = bf(&s, P0, &AIR_ELEMENTAL);
    let will = s.find_in_hand(P0, &SAKASHIMAS_WILL).unwrap();
    let both = GameAction::cast(P0, will)
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .modes(vec![0, 1])
        .build();
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
    let pool = Payment::from_pool();
    let s = cast_mode(&s, P0, &SAKASHIMAS_WILL, vec![], pool, Some(1));
    let s = choose(&resolve_top(&s), P0, vec![air]);
    assert_eq!(named(&s, P0, "Air Elemental").len(), 3);
    assert_eq!(named(&s, P1, "Elvish Warrior").len(), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(named(&s, P0, "Air Elemental").len(), 1);
    assert_eq!(named(&s, P0, "Grizzly Bears").len(), 1);
}

/// X counts the attackers with flying, itself included.
#[test]
fn siani_scries_for_each_attacker_with_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SIANI_EYE_OF_THE_STORM, AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P0, &[STORM_CROW])
        .unknown_library(P0, 5)
        .build();
    let attackers = [
        bf(&s, P0, &SIANI_EYE_OF_THE_STORM),
        bf(&s, P0, &AIR_ELEMENTAL),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &attackers, P1));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked, .. },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a scry, got {other:?}"),
    }
}

/// A land returned (a tapped one too) untaps it and gives it hexproof.
#[test]
fn trench_behemoth_untaps_for_a_land() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[TRENCH_BEHEMOTH, ISLAND])
        .build();
    let behemoth = bf(&s, P0, &TRENCH_BEHEMOTH);
    let island = bf(&s, P0, &ISLAND);
    let i = ability_index(&s, behemoth, "Untap this creature");
    assert!(activate(&s, P0, behemoth, i, vec![], Payment::default()).is_err());
    let returning = Payment {
        additional: vec![AdditionalCost::Return(island)],
        ..Payment::default()
    };
    let s = activate(&s, P0, behemoth, i, vec![], returning).unwrap();
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = resolve_top(&s);
    assert!(!s.object(behemoth).unwrap().tapped);
    assert!(s.has_keyword(behemoth, Keyword::Hexproof));
}

/// The creature must attack in its controller's next combat, and only then.
#[test]
fn trench_behemoth_makes_a_creature_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[TRENCH_BEHEMOTH])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play_land(&s, P0, &ISLAND);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let p1_attacks = |s: &GameState| {
        advance_until(
            s,
            |s| matches!(s.pending, Some(Decision::DeclareAttackers { player }) if player == P1),
        )
    };
    let s = p1_attacks(&s);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
    let s = try_declare_attack(&s, P1, &[bears], P0).unwrap();
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    let s = p1_attacks(&s);
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Any creature, yours or theirs, to an opponent only, for good.
#[test]
fn wrong_turn_gives_a_creature_away() {
    let s = Scenario::new()
        .hand(P0, &[WRONG_TURN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let to = |p| vec![Target::Player(p), Target::Object(bears)];
    assert!(try_cast(&s, P0, &WRONG_TURN, to(P0), Payment::from_pool()).is_err());
    let s = play(&s, P0, &WRONG_TURN, to(P1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// Each end step it triggers, and draws only in a turn you've cast a spell
/// from a graveyard or used an ability of a card there, wherever the card
/// is now; not for an opponent's, nor for a permanent's ability.
#[test]
fn laboratory_drudge_draws_after_using_a_graveyard() {
    let start = Scenario::new()
        .battlefield(P0, &[LABORATORY_DRUDGE, PRODIGAL_PYROMANCER])
        .graveyard(P0, &[THINK_TWICE, DREGSCAPE_ZOMBIE])
        .graveyard(P1, &[THINK_TWICE])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4);
    let start = plenty(plenty(start, P0), P1).build();
    let drawn = |s: &GameState| {
        let had = s.player(P0).hand.len();
        let end = advance_until(s, |s| s.turn.step == Step::End);
        assert!(!end.stack.is_empty(), "it triggers whatever happened");
        through_end_step(s).player(P0).hand.len() - had
    };
    assert_eq!(drawn(&start), 0);
    let ping = use_ability(
        &start,
        P0,
        &PRODIGAL_PYROMANCER,
        "damage",
        vec![Target::Player(P1)],
    );
    assert_eq!(drawn(&resolve_top(&ping.unwrap())), 0);
    let zombie = start.find_in_graveyard(P0, &DREGSCAPE_ZOMBIE).unwrap();
    let i = ability_index(&start, zombie, "Unearth");
    let unearthed = activate(&start, P0, zombie, i, vec![], Payment::from_pool()).unwrap();
    let unearthed = resolve_top(&unearthed);
    assert!(
        unearthed
            .find_on_battlefield(P0, &DREGSCAPE_ZOMBIE)
            .is_some()
    );
    assert_eq!(drawn(&unearthed), 1);
    let flashback = |s: &GameState, player| {
        let card = s.find_in_graveyard(player, &THINK_TWICE).unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        resolve_top(&cast_from(s, player, card, vec![], payment).unwrap())
    };
    assert_eq!(drawn(&flashback(&start, P0)), 1);
    let theirs = flashback(&act(&start, GameAction::pass(P0)), P1);
    assert_eq!(drawn(&theirs), 0);
}

/// "Draw that many cards instead": Opt's scry 1 becomes a second draw; an
/// opponent's scry is their own.
#[test]
fn eligeth_draws_instead_of_scrying() {
    let after = |controller: PlayerId| {
        let s = Scenario::new()
            .battlefield(controller, &[ELIGETH_CROSSROADS_AUGUR])
            .hand(P0, &[OPT])
            .library(P0, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Blue, 1)
            .build();
        play(&s, P0, &OPT, vec![])
    };
    let s = after(P0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(matches!(
        after(P1).pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Any number of players, none included; whether it's ten is settled as the
/// ability resolves.
#[test]
fn court_of_cunning_mills_two_or_ten() {
    let court = |monarch: PlayerId, targets: Vec<Target>| {
        let scenario = Scenario::new()
            .battlefield(P0, &[COURT_OF_CUNNING])
            .monarch(monarch);
        let s = choose_targets(&at_upkeep_of(scenario, P0), P0, targets);
        let s = resolve_top(&s);
        [P0, P1].map(|p| s.player(p).graveyard.len())
    };
    let both = || vec![Target::Player(P0), Target::Player(P1)];
    assert_eq!(court(P1, both()), [2, 2]);
    assert_eq!(court(P0, both()), [10, 10]);
    assert_eq!(court(P0, vec![Target::Player(P1)]), [0, 10]);
    assert_eq!(court(P0, vec![]), [0, 0]);
}
