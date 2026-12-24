//! Behaviour tests for the white Commander Masters (CMM) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many counters of this kind are on the permanent.
fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&kind)
        .copied()
        .unwrap_or(0)
}

/// Battle at the Helvault, chapters I and II: "For each player, exile up to
/// one target non-Saga, nonland permanent that player controls until this
/// Saga leaves the battlefield."
#[test]
fn battle_at_the_helvault_exiles_one_from_each_player_until_it_leaves() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[CRAW_WURM, MEMNITE, HISTORY_OF_BENALIA])
        .hand(P0, &[BATTLE_AT_THE_HELVAULT, DISENCHANT])
        .build();
    let s = play(&s, P0, &BATTLE_AT_THE_HELVAULT, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let refused = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    // Two of one player's, a land, a Saga.
    assert!(refused(vec![obj(wurm), obj(bf(&s, P1, &MEMNITE))]));
    assert!(refused(vec![obj(bf(&s, P0, &FOREST))]));
    assert!(refused(vec![obj(bf(&s, P1, &HISTORY_OF_BENALIA))]));
    // "Up to one": none is fine.
    assert!(!refused(vec![]));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears), obj(wurm)]));
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &CRAW_WURM);
    // It leaves: both come back, each under its owner's control.
    let saga = bf(&s, P0, &BATTLE_AT_THE_HELVAULT);
    let s = play(&s, P0, &DISENCHANT, vec![obj(saga)]);
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P1, &CRAW_WURM);
}

/// Ruling: if the Saga leaves before the chapter ability resolves, nothing
/// is exiled.
#[test]
fn battle_at_the_helvault_gone_first_exiles_nothing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[BATTLE_AT_THE_HELVAULT, DISENCHANT])
        .build();
    let s = play(&s, P0, &BATTLE_AT_THE_HELVAULT, vec![]);
    let s = choose_targets(&s, P0, vec![obj(bf(&s, P1, &CRAW_WURM))]);
    let saga = bf(&s, P0, &BATTLE_AT_THE_HELVAULT);
    let s = play(&s, P0, &DISENCHANT, vec![obj(saga)]);
    let s = resolve_stack(&s);
    bf(&s, P1, &CRAW_WURM);
}

/// Chapter III: "Create Avacyn, a legendary 8/8 white Angel creature token
/// with flying, vigilance, and indestructible."
#[test]
fn battle_at_the_helvault_ends_with_avacyn() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BATTLE_AT_THE_HELVAULT])
        .counters(
            P0,
            &BATTLE_AT_THE_HELVAULT,
            CounterKind::Named("lore".into()),
            1,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let avacyn = s.find_on_battlefield_named(P0, "Avacyn").unwrap();
    assert_eq!(pt(&s, avacyn), (8, 8));
    let c = s.characteristics(avacyn).unwrap();
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(c.has_subtype("Angel"));
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Indestructible] {
        assert!(s.has_keyword(avacyn, k));
    }
    assert!(s.find_on_battlefield(P0, &BATTLE_AT_THE_HELVAULT).is_none());
}

/// Gatewatch Beacon: enters with three loyalty counters and taps for {W};
/// "you may move a loyalty counter from this artifact onto that
/// planeswalker."
#[test]
fn gatewatch_beacon_moves_a_loyalty_counter_onto_an_entering_planeswalker() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GATEWATCH_BEACON, JACE_BELEREN])
        .build();
    let s = play(&s, P0, &GATEWATCH_BEACON, vec![]);
    let beacon = bf(&s, P0, &GATEWATCH_BEACON);
    assert_eq!(counters(&s, beacon, CounterKind::Loyalty), 3);
    let white = s.player(P0).mana_pool.get(ManaType::White);
    let tap = s
        .abilities_of(beacon)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let tapped = activate(&s, P0, beacon, tap, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::White), white + 1);

    let s = resolve_top(&play(&s, P0, &JACE_BELEREN, vec![]));
    let jace = bf(&s, P0, &JACE_BELEREN);
    let moved = option(&s, P0, 1);
    assert_eq!(counters(&moved, beacon, CounterKind::Loyalty), 2);
    assert_eq!(counters(&moved, jace, CounterKind::Loyalty), 4);
    let kept = option(&s, P0, 0);
    assert_eq!(counters(&kept, beacon, CounterKind::Loyalty), 3);
    assert_eq!(counters(&kept, jace, CounterKind::Loyalty), 3);
}

/// Gatewatch Beacon: with no loyalty counters on it, it doesn't trigger.
#[test]
fn gatewatch_beacon_without_counters_does_nothing() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GATEWATCH_BEACON])
        .hand(P0, &[JACE_BELEREN])
        .build();
    assert!(play(&s, P0, &JACE_BELEREN, vec![]).stack.is_empty());
}

/// Boon of the Spirit Realm: a blessing counter as it or another
/// enchantment you control enters; "Creatures you control get +1/+1 for
/// each blessing counter on this enchantment."
#[test]
fn boon_of_the_spirit_realm_grows_your_creatures_with_each_enchantment() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[BOON_OF_THE_SPIRIT_REALM, PACIFISM, MEMNITE])
        .build();
    let s = play(&s, P0, &BOON_OF_THE_SPIRIT_REALM, vec![]);
    let (bears, wurm) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &CRAW_WURM));
    assert_eq!(pt(&s, bears), (2, 2));
    let s = resolve_top(&s);
    let boon = bf(&s, P0, &BOON_OF_THE_SPIRIT_REALM);
    assert_eq!(counters(&s, boon, CounterKind::Named("blessing".into())), 1);
    assert_eq!(pt(&s, bears), (3, 3));
    // Not a creature entering; another enchantment, yes.
    let s = play(&s, P0, &MEMNITE, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_top(&play(&s, P0, &PACIFISM, vec![obj(wurm)]));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &MEMNITE)), (3, 3));
    assert_eq!(pt(&s, wurm), (6, 4));
}

/// Boon of the Spirit Realm: an opponent's enchantment adds nothing.
#[test]
fn boon_of_the_spirit_realm_ignores_an_opponents_enchantment() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[BOON_OF_THE_SPIRIT_REALM])
        .hand(P1, &[GLORIOUS_ANTHEM])
        .build();
    assert!(play(&s, P1, &GLORIOUS_ANTHEM, vec![]).stack.is_empty());
}

#[test]
fn onakke_oathkeeper_taxes_attacks_on_planeswalkers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN])
        .battlefield(P1, &[ONAKKE_OATHKEEPER, TEYO_THE_SHIELDMAGE])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let teyo = AttackTarget::Planeswalker(bf(&s, P1, &TEYO_THE_SHIELDMAGE));
    let player = AttackTarget::Player(P1);
    let mountain = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let declare = |attacks: [AttackTarget; 2], payment: Payment| {
        let attackers = [bears, giant].into_iter().zip(attacks);
        let attackers = attackers
            .map(|(attacker, target)| AttackDeclaration { attacker, target })
            .collect();
        let action = GameAction::declare_attackers(P0, attackers).payment(payment);
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    assert!(declare([player, player], Payment::default()).is_ok());
    assert!(declare([teyo, player], Payment::default()).is_err());
    assert!(declare([teyo, player], mountain.clone()).is_ok());
    assert!(declare([teyo, teyo], mountain).is_err(), "{{1}} for each");
}

#[test]
fn onakke_oathkeeper_returns_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 6])
        .graveyard(P0, &[ONAKKE_OATHKEEPER, TEYO_THE_SHIELDMAGE])
        .build();
    let keeper = s.find_in_graveyard(P0, &ONAKKE_OATHKEEPER).unwrap();
    let teyo = s.find_in_graveyard(P0, &TEYO_THE_SHIELDMAGE).unwrap();
    let i = ability_index(&s, keeper, "Return target planeswalker");
    let lands = Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS));
    let s = activate(&s, P0, keeper, i, vec![obj(teyo)], lands).unwrap();
    assert!(s.find_in_graveyard(P0, &ONAKKE_OATHKEEPER).is_none());
    let s = resolve_top(&s);
    let teyo = bf(&s, P0, &TEYO_THE_SHIELDMAGE);
    assert_eq!(counters(&s, teyo, CounterKind::Loyalty), 5);
}

#[test]
fn teyo_geometric_tactician_makes_a_wall_and_shares_a_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TEYO_GEOMETRIC_TACTICIAN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &TEYO_GEOMETRIC_TACTICIAN, vec![]);
    let s = resolve_stack(&s);
    let wall = s.find_on_battlefield_named(P0, "Wall Token").unwrap();
    assert_eq!(pt(&s, wall), (0, 4));
    assert!(s.has_keyword(wall, Keyword::Flying) && s.has_keyword(wall, Keyword::Defender));
    let teyo = bf(&s, P0, &TEYO_GEOMETRIC_TACTICIAN);
    let i = ability_index(&s, teyo, "+1");
    let s = activate(
        &s,
        P0,
        teyo,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 1));
}

#[test]
fn teyo_geometric_tactician_leaves_only_opponents_to_attack() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TEYO_GEOMETRIC_TACTICIAN,
                INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE,
            ],
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[TEYO_THE_SHIELDMAGE])
        .build();
    let targets = |s: &GameState| {
        let s = to_declare_attackers(s);
        queries::attack_options(&s, P0)[0].targets.clone()
    };
    assert_eq!(
        targets(&s).len(),
        3,
        "the player, their Teyo and the battle"
    );
    let teyo = bf(&s, P0, &TEYO_GEOMETRIC_TACTICIAN);
    let i = ability_index(&s, teyo, "−2");
    let s = resolve_top(&activate(&s, P0, teyo, i, vec![], Payment::default()).unwrap());
    let theirs = bf(&s, P1, &TEYO_THE_SHIELDMAGE);
    assert_eq!(
        targets(&s),
        [AttackTarget::Player(P1), AttackTarget::Planeswalker(theirs)]
    );
}

/// Regal Sliver: each Sliver that enters makes you the monarch, or, if you
/// are already, gives your Slivers +1/+1 until end of turn.
#[test]
fn regal_sliver_crowns_you_then_strengthens_slivers() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[REGAL_SLIVER, PLATED_SLIVER])
        .build();
    let s = resolve_stack(&play(&s, P0, &REGAL_SLIVER, vec![]));
    let regal = bf(&s, P0, &REGAL_SLIVER);
    assert_eq!(s.monarch, Some(P0));
    let size = pt(&s, regal);
    assert_eq!(size, (3, 3));
    let s = resolve_stack(&play(&s, P0, &PLATED_SLIVER, vec![]));
    // Plated Sliver gives +0/+1 too.
    assert_eq!(pt(&s, regal), (4, 5));
    assert_eq!(pt(&s, bf(&s, P0, &PLATED_SLIVER)), (2, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

// ----- Losheel, Clockwork Scholar ----------------------------------------------------------

/// Combat damage to your attacking artifact creatures is prevented; not to
/// other creatures, nor other damage.
#[test]
fn losheel_shields_attacking_artifact_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOSHEEL_CLOCKWORK_SCHOLAR, MEMNITE, ELITE_VANGUARD])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .build();
    let memnite = bf(&s, P0, &MEMNITE);
    let vanguard = bf(&s, P0, &ELITE_VANGUARD);
    let s = to_declare_blockers(&attack(&s, P0, &[memnite, vanguard], P1));
    let blocks = [
        (bf(&s, P1, &GRIZZLY_BEARS), memnite),
        (bf(&s, P1, &HILL_GIANT), vanguard),
    ];
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(s.find_on_battlefield(P0, &ELITE_VANGUARD).is_none());
    assert_eq!(s.object(memnite).unwrap().damage, 0);
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(memnite)]);
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_none());
}

/// A blocking artifact creature isn't covered.
#[test]
fn losheel_does_nothing_for_blockers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOSHEEL_CLOCKWORK_SCHOLAR, MEMNITE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    let s = block(&s, P0, bf(&s, P0, &MEMNITE), giant);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_none());
}

#[test]
fn losheel_draws_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LOSHEEL_CLOCKWORK_SCHOLAR])
        .hand(P0, &[GRIZZLY_BEARS, SOL_RING, MEMNITE, ORNITHOPTER])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 5)
        .build();
    // Neither a creature nor an artifact alone will do.
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &SOL_RING, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_stack(&play(&s, P0, &MEMNITE, vec![]));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert!(s.stack.is_empty());
}
