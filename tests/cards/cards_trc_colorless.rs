//! Behaviour tests for the colorless Star Trek Commander (TRC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mechanics::station::charge;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn colorless(scenario: Scenario, n: u32) -> Scenario {
    scenario.mana(P0, ManaType::Colorless, n)
}

fn count_of(s: &GameState, player: PlayerId, card: &OracleId) -> usize {
    s.find_all_on_battlefield(player, card).len()
}

fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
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

/// A ship on P0's battlefield with `n` charge counters, at declare attackers.
fn ship_with(card: &OracleId, n: u32) -> Scenario {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(card))
        .counters(P0, card, charge(), n)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

/// The ship isn't a creature with one counter fewer than `n`, and with `n`
/// is a creature of this size with these keywords.
fn becomes_a_creature_at(card: &OracleId, n: u32, size: (i32, i32), keywords: &[Keyword]) {
    let s = ship_with(card, n - 1).build();
    let ship = bf(&s, P0, card);
    assert!(!s.is_creature(ship));
    for k in keywords {
        assert!(!s.has_keyword(ship, *k), "{k:?} below {n}");
    }
    let s = ship_with(card, n).build();
    let ship = bf(&s, P0, card);
    assert!(s.is_creature(ship));
    assert!(
        s.characteristics(ship)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!(pt(&s, ship), size);
    for k in keywords {
        assert!(s.has_keyword(ship, *k), "{k:?} at {n}");
    }
}

fn combat_damage_dealt(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Class-4 Tactical Cube: "When this Spacecraft enters, create two 1/1
/// colorless Borg artifact creature tokens."
#[test]
fn class_4_tactical_cube_enters_with_two_borg() {
    let s = colorless(Scenario::new(), 4)
        .hand(P0, &[CLASS_4_TACTICAL_CUBE])
        .build();
    let s = resolve_top(&play(&s, P0, &CLASS_4_TACTICAL_CUBE, vec![]));
    let borg = tokens(&s, P0, "Borg Token");
    assert_eq!(borg.len(), 2);
    for b in &borg {
        assert_eq!(pt(&s, *b), (1, 1), "no bonus below 7");
        assert!(
            s.characteristics(*b)
                .unwrap()
                .types
                .contains(&CardType::Artifact)
        );
    }
}

/// Class-4 Tactical Cube: "7+ | Flying. Artifact creatures you control get
/// +1/+1", which includes the Cube itself; the bonus is part of the 7+
/// striation.
#[test]
fn class_4_tactical_cube_pumps_artifact_creatures_at_seven() {
    let position = |n| {
        ship_with(&CLASS_4_TACTICAL_CUBE, n)
            .battlefield(P0, &[MEMNITE, BEAR_CUB, SOL_RING])
            .battlefield(P1, &[ORNITHOPTER])
            .build()
    };
    let s = position(6);
    let cube = bf(&s, P0, &CLASS_4_TACTICAL_CUBE);
    assert!(!s.is_creature(cube));
    assert_eq!(pt(&s, bf(&s, P0, &MEMNITE)), (1, 1));
    let s = position(7);
    let cube = bf(&s, P0, &CLASS_4_TACTICAL_CUBE);
    assert!(s.is_creature(cube) && s.has_keyword(cube, Keyword::Flying));
    assert_eq!(pt(&s, cube), (5, 5), "4/4 and itself an artifact creature");
    assert_eq!(pt(&s, bf(&s, P0, &MEMNITE)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2), "not an artifact");
    assert_eq!(pt(&s, bf(&s, P1, &ORNITHOPTER)), (0, 2), "an opponent's");
}

/// Class-4 Tactical Cube is stationed with a Borg's power.
#[test]
fn class_4_tactical_cube_stations() {
    let s = Scenario::new()
        .battlefield(P0, &[CLASS_4_TACTICAL_CUBE, SERRA_ANGEL, HILL_GIANT])
        .build();
    let cube = bf(&s, P0, &CLASS_4_TACTICAL_CUBE);
    let s = station(&s, cube, bf(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.object(cube).unwrap().counter(&charge()), 4);
    let s = station(&s, cube, bf(&s, P0, &HILL_GIANT));
    assert_eq!(s.object(cube).unwrap().counter(&charge()), 7);
    assert!(s.is_creature(cube));
}

/// Command Chair: "This artifact enters tapped. {T}: Add three mana of any
/// one color. {T}: Add X mana of any one color, where X is the greatest mana
/// value among commanders you control" (nobody has a commander here).
#[test]
fn command_chair_enters_tapped_and_adds_three_of_one_color() {
    let s = colorless(Scenario::new(), 6)
        .hand(P0, &[COMMAND_CHAIR])
        .build();
    let s = play(&s, P0, &COMMAND_CHAIR, vec![]);
    assert!(s.object(bf(&s, P0, &COMMAND_CHAIR)).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[COMMAND_CHAIR, CRAW_WURM])
        .build();
    let chair = bf(&s, P0, &COMMAND_CHAIR);
    let mana: Vec<usize> = s
        .abilities_of(chair)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(mana.len(), 2);
    let add = |i, kind| activate_for_mana(&s, P0, chair, i, Payment::default(), kind);
    let three = add(mana[0], ManaType::Blue).unwrap();
    assert_eq!(three.player(P0).mana_pool.get(ManaType::Blue), 3);
    assert_eq!(three.player(P0).mana_pool.total(), 3);
    assert!(add(mana[0], ManaType::Colorless).is_err(), "a color");
    if let Ok(none) = add(mana[1], ManaType::Blue) {
        assert_eq!(none.player(P0).mana_pool.total(), 0, "no commander: X is 0");
    }
}

/// Disruptor Pistol: "{4}, {T}, Sacrifice this artifact: It deals 5 damage to
/// target creature."
#[test]
fn disruptor_pistol_deals_five_to_a_creature() {
    let s = colorless(Scenario::new(), 4)
        .battlefield(P0, &[DISRUPTOR_PISTOL])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        use_ability(
            &s,
            P0,
            &DISRUPTOR_PISTOL,
            "5 damage",
            vec![Target::Player(P1)]
        )
        .is_err()
    );
    let s = use_ability(&s, P0, &DISRUPTOR_PISTOL, "5 damage", vec![obj(angel)]).unwrap();
    assert_eq!(
        count_of(&s, P0, &DISRUPTOR_PISTOL),
        0,
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P1, &SERRA_ANGEL), 0, "toughness 4");
}

/// I.K.S. Negh'Var: "Klingons and Warriors you control have vigilance", and
/// the ship itself only at 10+.
#[test]
fn iks_neghvar_gives_klingons_and_warriors_vigilance() {
    becomes_a_creature_at(
        &I_K_S_NEGHVAR_IMPERIAL_FLAGSHIP,
        10,
        (6, 6),
        &[Keyword::Flying, Keyword::Vigilance],
    );
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                I_K_S_NEGHVAR_IMPERIAL_FLAGSHIP,
                WARSHIP_FLIGHT_CREW,
                GRIZZLY_BEARS,
                AVIAN_CHANGELING,
            ],
        )
        .battlefield(P1, &[WARSHIP_FLIGHT_CREW])
        .build();
    let vigilant = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Vigilance);
    assert!(vigilant(P0, &WARSHIP_FLIGHT_CREW), "a Klingon Pilot");
    assert!(vigilant(P0, &AVIAN_CHANGELING), "every creature type");
    assert!(!vigilant(P0, &GRIZZLY_BEARS), "neither");
    assert!(!vigilant(P1, &WARSHIP_FLIGHT_CREW), "an opponent's");
}

/// Jefferies Tube: "{2}, {T}: Put two charge counters on target artifact.
/// {3}, {T}: Target creature you control can't be blocked this turn."
#[test]
fn jefferies_tube_charges_and_sneaks() {
    let s = colorless(Scenario::new(), 3)
        .battlefield(P0, &[JEFFERIES_TUBE, BEAR_CUB, WASTES, WASTES, WASTES])
        .battlefield(P1, &[SOL_RING, HILL_GIANT])
        .build();
    let (ring, bear, giant) = (
        bf(&s, P1, &SOL_RING),
        bf(&s, P0, &BEAR_CUB),
        bf(&s, P1, &HILL_GIANT),
    );
    let using = |text, target| use_ability(&s, P0, &JEFFERIES_TUBE, text, vec![obj(target)]);
    assert!(using("charge counters", bear).is_err(), "not an artifact");
    let charged = resolve_top(&using("charge counters", ring).unwrap());
    assert_eq!(charged.object(ring).unwrap().counter(&charge()), 2);
    assert!(using("can't be blocked", giant).is_err(), "not yours");
    let sneaky = resolve_top(&using("can't be blocked", bear).unwrap());
    let sneaky = to_declare_attackers(&sneaky);
    let sneaky = to_declare_blockers(&attack(&sneaky, P0, &[bear], P1));
    assert!(try_declare_blocks(&sneaky, P1, &[(giant, bear)]).is_err());
}

/// Jefferies Tube: "{4}, {T}: Draw a card. You may put a land card from your
/// hand onto the battlefield tapped": the drawn card may be the land, and
/// it's optional.
#[test]
fn jefferies_tube_draws_and_puts_a_land() {
    let s = colorless(Scenario::new(), 4)
        .battlefield(P0, &[JEFFERIES_TUBE])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &JEFFERIES_TUBE, "Draw a card", vec![]).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let kept = choose(&s, P0, vec![]);
    assert_eq!(kept.player(P0).hand.len(), 2);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card"
    );
    let put = choose(&s, P0, vec![forest]);
    assert!(put.object(bf(&put, P0, &FOREST)).unwrap().tapped);
    assert_eq!(put.player(P0).hand.len(), 1);
}

/// K'Vort-Class Raider: "During your turn, this Spacecraft and creatures you
/// control have hexproof", creature or not.
#[test]
fn kvort_class_raider_gives_hexproof_on_your_turn() {
    becomes_a_creature_at(
        &KVORT_CLASS_RAIDER,
        4,
        (5, 3),
        &[Keyword::Flying, Keyword::Menace, Keyword::Haste],
    );
    let position = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[KVORT_CLASS_RAIDER, BEAR_CUB, SOL_RING])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build()
    };
    let s = position(P0);
    let hexproof = |s: &GameState, p, c: &OracleId| s.has_keyword(bf(s, p, c), Keyword::Hexproof);
    assert!(hexproof(&s, P0, &KVORT_CLASS_RAIDER), "not a creature");
    assert!(hexproof(&s, P0, &BEAR_CUB));
    assert!(!hexproof(&s, P0, &SOL_RING));
    assert!(!hexproof(&s, P1, &GRIZZLY_BEARS));
    let s = position(P1);
    assert!(!hexproof(&s, P0, &KVORT_CLASS_RAIDER));
    assert!(!hexproof(&s, P0, &BEAR_CUB));
}

/// K't'inga-Class Battle Cruiser: "Whenever this Spacecraft enters or
/// attacks, one or two target Klingons and/or Warriors you control gain
/// flying until end of turn."
#[test]
fn ktinga_class_battle_cruiser_enters_and_gives_flying() {
    let s = colorless(Scenario::new(), 3)
        .hand(P0, &[KTINGA_CLASS_BATTLE_CRUISER])
        .battlefield(P0, &[WARSHIP_FLIGHT_CREW, MEKLETH_BERSERKER, BEAR_CUB])
        .battlefield(P1, &[WARSHIP_FLIGHT_CREW])
        .build();
    let (crew, berserker) = (
        bf(&s, P0, &WARSHIP_FLIGHT_CREW),
        bf(&s, P0, &MEKLETH_BERSERKER),
    );
    let s = play(&s, P0, &KTINGA_CLASS_BATTLE_CRUISER, vec![]);
    let refused = |targets| {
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
    assert!(refused(vec![]), "at least one");
    assert!(refused(vec![obj(crew), obj(crew)]), "two different ones");
    assert!(refused(vec![obj(bf(&s, P0, &BEAR_CUB))]));
    assert!(refused(vec![obj(bf(&s, P1, &WARSHIP_FLIGHT_CREW))]));
    let one = resolve_top(&choose_targets(&s, P0, vec![obj(crew)]));
    assert!(one.has_keyword(crew, Keyword::Flying));
    assert!(!one.has_keyword(berserker, Keyword::Flying));
    let two = resolve_top(&choose_targets(&s, P0, vec![obj(crew), obj(berserker)]));
    assert!(two.has_keyword(crew, Keyword::Flying));
    assert!(two.has_keyword(berserker, Keyword::Flying));
}

/// K't'inga-Class Battle Cruiser: attacking at 4+, and with no Klingon or
/// Warrior the ability has no target.
#[test]
fn ktinga_class_battle_cruiser_attacks() {
    becomes_a_creature_at(&KTINGA_CLASS_BATTLE_CRUISER, 4, (5, 5), &[Keyword::Flying]);
    let s = ship_with(&KTINGA_CLASS_BATTLE_CRUISER, 4)
        .battlefield(P0, &[WARSHIP_FLIGHT_CREW])
        .build();
    let ship = bf(&s, P0, &KTINGA_CLASS_BATTLE_CRUISER);
    let crew = bf(&s, P0, &WARSHIP_FLIGHT_CREW);
    let s = attack(&s, P0, &[ship, crew], P1);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![obj(crew)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(crew, Keyword::Flying));

    let s = ship_with(&KTINGA_CLASS_BATTLE_CRUISER, 4).build();
    let s = attack(&s, P0, &[bf(&s, P0, &KTINGA_CLASS_BATTLE_CRUISER)], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Planet Killer: "Whenever this creature deals combat damage to a player,
/// put a +1/+1 counter on it for each land that player controls."
#[test]
fn planet_killer_grows_for_each_of_that_players_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANET_KILLER, FOREST])
        .battlefield(P1, &[PLAINS, PLAINS, ISLAND, SOL_RING])
        .build();
    let killer = bf(&s, P0, &PLANET_KILLER);
    assert!(
        s.has_keyword(killer, Keyword::Flying) && s.has_keyword(killer, Keyword::Indestructible)
    );
    let s = hit_unblocked(&s, killer);
    assert_eq!(s.player(P1).life, 11);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, killer), (12, 12), "three lands");
}

/// Planet Killer: "This creature attacks each combat if able"; tapped or
/// summoning sick, it doesn't have to.
#[test]
fn planet_killer_must_attack_if_able() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PLANET_KILLER])
        .build();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_tapped(P0, &[PLANET_KILLER])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    act(&s, GameAction::declare_attackers(P0, vec![]).build());
}

/// Queen's Diamond: "{T}: Choose a color. Add one mana of that color for each
/// charge counter on Queen's Diamond. Spend this mana only to cast your
/// commander": with no commander it pays for nothing.
#[test]
fn queens_diamond_mana_casts_only_a_commander() {
    becomes_a_creature_at(
        &QUEENS_DIAMOND,
        8,
        (5, 5),
        &[Keyword::Flying, Keyword::Vigilance, Keyword::Haste],
    );
    let s = Scenario::new()
        .battlefield(P0, &[QUEENS_DIAMOND])
        .counters(P0, &QUEENS_DIAMOND, charge(), 3)
        .hand(P0, &[LIGHTNING_BOLT, KRUGE_GENESIS_SEEKER])
        .build();
    let diamond = bf(&s, P0, &QUEENS_DIAMOND);
    let s = activate_for_mana(&s, P0, diamond, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    let bolt = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()).is_err());
    assert!(
        try_cast(&s, P0, &KRUGE_GENESIS_SEEKER, vec![], Payment::from_pool()).is_err(),
        "a legendary creature isn't your commander"
    );
}

fn partition_mode(
    s: &GameState,
    mode: usize,
    kind: CounterKind,
) -> Result<GameState, InvalidAction> {
    let id = bf(s, P0, &RECONNAISSANCE_PARTITION);
    let i = ability_index(s, id, "Remove a counter");
    apply(
        s,
        GameAction::activate(P0, id, i)
            .mode(mode)
            .payment(Payment {
                additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(id, kind, 1)])],
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Reconnaissance Partition: "This creature enters with two charge counters
/// on it."
#[test]
fn reconnaissance_partition_enters_with_two_charge_counters() {
    let s = colorless(Scenario::new(), 4)
        .hand(P0, &[RECONNAISSANCE_PARTITION])
        .build();
    let s = play(&s, P0, &RECONNAISSANCE_PARTITION, vec![]);
    let id = bf(&s, P0, &RECONNAISSANCE_PARTITION);
    assert_eq!(s.object(id).unwrap().counter(&charge()), 2);
    assert!(
        partition_mode(&s, 1, charge()).is_err(),
        "summoning sick: {{T}}"
    );
}

/// Reconnaissance Partition: "{T}, Remove a counter from this creature:
/// Choose one — Search for a basic land card, put it onto the battlefield
/// tapped, then shuffle; or draw a card." Any kind of counter.
#[test]
fn reconnaissance_partition_searches_or_draws() {
    let position = |kind: Option<CounterKind>| {
        let s = Scenario::new()
            .battlefield(P0, &[RECONNAISSANCE_PARTITION, BEAR_CUB])
            .counters(P0, &BEAR_CUB, charge(), 1)
            .library(P0, &[BEAR_CUB, FOREST, WASTES]);
        match kind {
            Some(kind) => s.counters(P0, &RECONNAISSANCE_PARTITION, kind, 1),
            None => s,
        }
        .build()
    };
    let bare = position(None);
    assert!(
        partition_mode(&bare, 1, charge()).is_err(),
        "no counter on it"
    );
    let s = position(Some(charge()));
    let drawn = resolve_top(&partition_mode(&s, 1, charge()).unwrap());
    let id = bf(&drawn, P0, &RECONNAISSANCE_PARTITION);
    assert_eq!(drawn.object(id).unwrap().counter(&charge()), 0);
    assert!(drawn.object(id).unwrap().tapped);
    assert_eq!(drawn.player(P0).hand.len(), 1);
    let s = position(Some(CounterKind::PlusOnePlusOne));
    let s = resolve_top(&partition_mode(&s, 0, CounterKind::PlusOnePlusOne).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    assert_eq!(pt(&s, bf(&s, P0, &RECONNAISSANCE_PARTITION)), (3, 3));
    assert_eq!(s.player(P0).library.len(), 2);
}

/// S.S. Botany Bay: "{T}: Each opponent exiles a card from their graveyard.
/// You may exile a card from your graveyard." The opponent chooses theirs.
#[test]
fn ss_botany_bay_exiles_from_each_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[S_S_BOTANY_BAY])
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .graveyard(P1, &[BEAR_CUB, HILL_GIANT])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &S_S_BOTANY_BAY, "exiles a card", vec![]).unwrap());
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![giant]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).graveyard.len(), 2, "you may");
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.exile.len(), 2);
    assert!(s.pending.is_none());
}

/// S.S. Botany Bay: with empty graveyards nothing happens.
#[test]
fn ss_botany_bay_with_empty_graveyards() {
    let s = Scenario::new().battlefield(P0, &[S_S_BOTANY_BAY]).build();
    let s = resolve_top(&use_ability(&s, P0, &S_S_BOTANY_BAY, "exiles a card", vec![]).unwrap());
    assert!(s.pending.is_none() && s.exile.is_empty());
}

/// S.S. Botany Bay: "Whenever S.S. Botany Bay deals combat damage to a
/// player, return each creature card you own exiled with it to the
/// battlefield": not an opponent's, nor a noncreature, nor one exiled by
/// something else.
#[test]
fn ss_botany_bay_returns_your_creatures_exiled_with_it() {
    becomes_a_creature_at(&S_S_BOTANY_BAY, 8, (3, 5), &[Keyword::Flying]);
    let mut s = Scenario::new()
        .battlefield(P0, &[S_S_BOTANY_BAY])
        .counters(P0, &S_S_BOTANY_BAY, charge(), 8)
        .graveyard(P0, &[SERRA_ANGEL, SHOCK, GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT, CRAW_WURM, BEAR_CUB])
        .exile(P0, &[LLANOWAR_ELVES])
        .build();
    let ship = bf(&s, P0, &S_S_BOTANY_BAY);
    for (mine, theirs) in [
        (SERRA_ANGEL, HILL_GIANT),
        (SHOCK, CRAW_WURM),
        (GRIZZLY_BEARS, BEAR_CUB),
    ] {
        s.object_mut(ship).unwrap().tapped = false;
        s = resolve_top(&use_ability(&s, P0, &S_S_BOTANY_BAY, "exiles a card", vec![]).unwrap());
        if matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })) {
            s = choose(&s, P1, vec![s.find_in_graveyard(P1, &theirs).unwrap()]);
        }
        s = choose(&s, P0, vec![s.find_in_graveyard(P0, &mine).unwrap()]);
    }
    assert_eq!(s.exile.len(), 7);
    s.object_mut(ship).unwrap().tapped = false;
    let s = resolve_top(&hit_unblocked(&s, ship));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(count_of(&s, P0, &SERRA_ANGEL), 1);
    assert_eq!(count_of(&s, P0, &GRIZZLY_BEARS), 1);
    assert_eq!(count_of(&s, P0, &LLANOWAR_ELVES), 0, "not exiled with it");
    assert_eq!(s.exile.len(), 5, "theirs, the Shock and the Elves");
}

/// S.S. Botany Bay: destroyed with its trigger on the stack, it still returns
/// what was exiled with it (rules 113.7a, 608.2h).
#[test]
fn ss_botany_bay_destroyed_in_response_still_returns_them() {
    let mut s = Scenario::new()
        .battlefield(P0, &[S_S_BOTANY_BAY, MOUNTAIN, MOUNTAIN])
        .counters(P0, &S_S_BOTANY_BAY, charge(), 8)
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[SMELT])
        .build();
    let ship = bf(&s, P0, &S_S_BOTANY_BAY);
    s = resolve_top(&use_ability(&s, P0, &S_S_BOTANY_BAY, "exiles a card", vec![]).unwrap());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    s = choose(&s, P0, vec![angel]);
    s.object_mut(ship).unwrap().tapped = false;
    let s = hit_unblocked(&s, ship);
    assert_eq!(s.stack.len(), 1);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMELT,
        vec![obj(ship)],
        Payment::tap(&mountains),
    ));
    assert_eq!(count_of(&s, P0, &S_S_BOTANY_BAY), 0);
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, &SERRA_ANGEL), 1);
}

/// Starfleet Communicator: "When you cast this spell, copy it. (The copy
/// becomes a token.)"
#[test]
fn starfleet_communicator_copies_itself() {
    let s = colorless(Scenario::new(), 3)
        .hand(P0, &[STARFLEET_COMMUNICATOR])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &STARFLEET_COMMUNICATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_of(&s, P0, &STARFLEET_COMMUNICATOR), 2);
    let copies = s.permanents().filter(|o| o.card.is_token).count();
    assert_eq!(copies, 1);
    let id = bf(&s, P0, &STARFLEET_COMMUNICATOR);
    assert_eq!(
        s.characteristics(id).unwrap().subtypes,
        vec!["Communicator".to_string(), "Equipment".to_string()]
    );
}

/// Starfleet Communicator: "draw X cards, then you may put up to X land cards
/// from your hand onto the battlefield tapped, where X is the number of other
/// creatures you control with a Communicator attached to them": creatures,
/// not Communicators, and never the attacker's own.
#[test]
fn starfleet_communicator_draws_for_other_creatures_with_communicators() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[CRAW_WURM])
        .attached(P0, &STARFLEET_COMMUNICATOR, P0, &BEAR_CUB)
        .attached(P0, &COMBADGE, P0, &BEAR_CUB)
        .attached(P0, &COMBADGE, P0, &GRIZZLY_BEARS)
        .attached(P0, &COMBADGE, P0, &GRIZZLY_BEARS)
        .attached(P0, &COMBADGE, P0, &HILL_GIANT)
        .attached(P0, &COMBADGE, P1, &CRAW_WURM)
        .hand(P0, &[PLAINS])
        .library(P0, &[FOREST, ISLAND, SHOCK])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1);
    // Combadge's own attack trigger is on the stack too.
    let mut s = s;
    while s.pending.is_none() && !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "X is 2: the Bears and the Giant"
    );
    let hand = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let all = vec![hand(&PLAINS), hand(&FOREST), hand(&ISLAND)];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: all
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 3);
    let put = choose(&s, P0, vec![hand(&PLAINS), hand(&ISLAND)]);
    assert!(put.object(bf(&put, P0, &PLAINS)).unwrap().tapped);
    assert!(put.object(bf(&put, P0, &ISLAND)).unwrap().tapped);
    assert_eq!(put.player(P0).hand.len(), 1);
}

/// Starfleet Communicator: with no other such creature, X is 0.
#[test]
fn starfleet_communicator_alone_draws_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &STARFLEET_COMMUNICATOR, P0, &BEAR_CUB)
        .hand(P0, &[PLAINS])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_stack(&attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(count_of(&s, P0, &PLAINS), 0);
}

/// Starship Enterprise: "Landfall — Whenever a land you control enters, put
/// four charge counters on Starship Enterprise."
#[test]
fn starship_enterprise_charges_with_landfall() {
    becomes_a_creature_at(&STARSHIP_ENTERPRISE, 16, (4, 6), &[Keyword::Flying]);
    let s = Scenario::new()
        .battlefield(P0, &[STARSHIP_ENTERPRISE])
        .counters(P0, &STARSHIP_ENTERPRISE, charge(), 12)
        .hand(P0, &[FOREST])
        .build();
    let ship = bf(&s, P0, &STARSHIP_ENTERPRISE);
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.object(ship).unwrap().counter(&charge()), 16);
    assert!(s.is_creature(ship), "4 counters at a time");
}

/// Starship Enterprise: "Whenever Starship Enterprise deals combat damage to
/// a player, draw that many cards."
#[test]
fn starship_enterprise_draws_that_many() {
    let s = ship_with(&STARSHIP_ENTERPRISE, 16).build();
    let ship = bf(&s, P0, &STARSHIP_ENTERPRISE);
    let s = combat_damage_dealt(&attack(&s, P0, &[ship], P1));
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
}

fn guardian(mana: u32) -> Scenario {
    colorless(Scenario::new(), mana)
        .battlefield(P0, &[THE_GUARDIAN_OF_FOREVER, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

fn sacrifice_to_guardian(s: &GameState, creature: ObjectId) -> Result<GameState, InvalidAction> {
    let id = bf(s, P0, &THE_GUARDIAN_OF_FOREVER);
    let i = ability_index(s, id, "Sacrifice another");
    activate(s, P0, id, i, vec![], sacrificing(creature))
}

/// The Guardian of Forever: "{4}, Sacrifice another nontoken creature: Return
/// that card to the battlefield under its owner's control at the beginning of
/// the next end step."
#[test]
fn guardian_of_forever_returns_the_sacrificed_card() {
    let s = guardian(4).build();
    let id = bf(&s, P0, &THE_GUARDIAN_OF_FOREVER);
    assert!(s.has_keyword(id, Keyword::Defender));
    assert!(sacrifice_to_guardian(&s, id).is_err(), "another");
    let s = resolve_top(&sacrifice_to_guardian(&s, bf(&s, P0, &SERRA_ANGEL)).unwrap());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_stack(&s);
    assert_eq!(count_of(&s, P0, &SERRA_ANGEL), 1);
}

/// The Guardian of Forever: a token can't be sacrificed for it.
#[test]
fn guardian_of_forever_refuses_a_token() {
    let s = guardian(4)
        .permanent(
            P0,
            CardDefinition::creature_token("Rabbit", &[], &["Rabbit"], 1, 1),
        )
        .build();
    let rabbit = s
        .permanents()
        .find(|o| o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert!(sacrifice_to_guardian(&s, rabbit).is_err());
}

/// The Guardian of Forever: a creature you stole returns under its owner's
/// control.
#[test]
fn guardian_of_forever_returns_a_stolen_creature_to_its_owner() {
    let s = colorless(Scenario::new(), 4)
        .battlefield(P0, &[THE_GUARDIAN_OF_FOREVER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P1, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![obj(angel)]);
    let s = resolve_top(&sacrifice_to_guardian(&s, angel).unwrap());
    let back = |s: &GameState| {
        resolve_stack(&advance_until(s, |s| {
            s.turn.step == Step::End && s.priority.is_some()
        }))
    };
    let returned = back(&s);
    assert_eq!(count_of(&returned, P1, &SERRA_ANGEL), 1);
    assert_eq!(count_of(&returned, P0, &SERRA_ANGEL), 0);
}

/// The Guardian of Forever: a card that left the graveyard meanwhile is a new
/// object and doesn't return (400.7).
#[test]
fn guardian_of_forever_loses_a_card_that_left_the_graveyard() {
    let s = guardian(4)
        .hand(P0, &[DISENTOMB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&sacrifice_to_guardian(&s, bf(&s, P0, &SERRA_ANGEL)).unwrap());
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = play(&s, P0, &DISENTOMB, vec![obj(angel)]);
    let s = resolve_stack(&advance_until(&s, |s| {
        s.turn.step == Step::End && s.priority.is_some()
    }));
    assert_eq!(count_of(&s, P0, &SERRA_ANGEL), 0);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// The Guardian of Forever: a card exiled instead of dying is still "that
/// card" and returns.
#[test]
fn guardian_of_forever_returns_a_card_exiled_instead() {
    let s = guardian(4).battlefield(P1, &[REST_IN_PEACE]).build();
    let s = resolve_top(&sacrifice_to_guardian(&s, bf(&s, P0, &SERRA_ANGEL)).unwrap());
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_stack(&s);
    assert_eq!(count_of(&s, P0, &SERRA_ANGEL), 1);
}

/// The Sword of Kahless: "Equipped creature gets +2/+2 and has 'Whenever this
/// creature attacks, look at the top five cards of your library. You may put
/// a Klingon or Warrior creature card from among them onto the battlefield.
/// Put the rest on the bottom ... in a random order.'"
#[test]
fn sword_of_kahless_finds_a_klingon_or_warrior() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THE_SWORD_OF_KAHLESS, P0, &BEAR_CUB)
        .library(
            P0,
            &[
                FOREST,
                SERRA_ANGEL,
                WARSHIP_FLIGHT_CREW,
                NAMELESS_INVERSION,
                PLAINS,
                MEKLETH_BERSERKER,
            ],
        )
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (4, 4));
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let lib = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let refused = |id| {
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
    assert!(refused(lib(&SERRA_ANGEL)));
    assert!(refused(lib(&NAMELESS_INVERSION)), "not a creature card");
    assert!(refused(lib(&MEKLETH_BERSERKER)), "the sixth card");
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).library.len(), 6);
    assert_eq!(
        none.player(P0).library.first(),
        Some(&lib(&MEKLETH_BERSERKER)),
        "the five are on the bottom"
    );
    let put = choose(&s, P0, vec![lib(&WARSHIP_FLIGHT_CREW)]);
    assert_eq!(count_of(&put, P0, &WARSHIP_FLIGHT_CREW), 1);
    assert_eq!(put.player(P0).library.len(), 5);
}

fn gone(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// U.S.S. Defiant, Mirror Migrant: "Flash. When U.S.S. Defiant enters, it and
/// up to one target creature you control phase out", and what's attached to
/// them; they phase in as you untap.
#[test]
fn defiant_mirror_migrant_phases_out_with_a_creature() {
    let s = colorless(Scenario::new(), 2)
        .active_player(P1)
        .hand(P0, &[U_S_S_DEFIANT_MIRROR_MIGRANT])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &COMBADGE, P0, &BEAR_CUB)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &U_S_S_DEFIANT_MIRROR_MIGRANT, vec![]);
    let ship = bf(&s, P0, &U_S_S_DEFIANT_MIRROR_MIGRANT);
    let (bear, badge) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &COMBADGE));
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let alone = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(gone(&alone, ship) && !gone(&alone, bear));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(gone(&s, ship) && gone(&s, bear) && gone(&s, badge));
    assert!(!gone(&s, bf(&s, P0, &HILL_GIANT)));
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority == Some(P0));
    assert!(!gone(&s, ship) && !gone(&s, bear) && !gone(&s, badge));
    assert_eq!(s.object(badge).unwrap().attached_to, Some(bear));
}

/// U.S.S. Defiant, Mirror Migrant, ruling: with its target illegal as it
/// resolves, nothing phases out.
#[test]
fn defiant_mirror_migrant_does_nothing_when_its_target_is_gone() {
    becomes_a_creature_at(&U_S_S_DEFIANT_MIRROR_MIGRANT, 8, (5, 5), &[Keyword::Flying]);
    let s = colorless(Scenario::new(), 2)
        .hand(P0, &[U_S_S_DEFIANT_MIRROR_MIGRANT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let s = play(&s, P0, &U_S_S_DEFIANT_MIRROR_MIGRANT, vec![]);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = act(&s, GameAction::pass(P0));
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_stack(&s);
    assert_eq!(count_of(&s, P0, &BEAR_CUB), 0);
    assert!(!gone(&s, bf(&s, P0, &U_S_S_DEFIANT_MIRROR_MIGRANT)));
}

/// U.S.S. Defiant, Tough Little Ship: "When U.S.S. Defiant enters, destroy up
/// to one target artifact or enchantment."
#[test]
fn defiant_tough_little_ship_destroys_up_to_one() {
    becomes_a_creature_at(
        &U_S_S_DEFIANT_TOUGH_LITTLE_SHIP,
        5,
        (7, 4),
        &[Keyword::Flying, Keyword::Hexproof],
    );
    let s = colorless(Scenario::new(), 6)
        .hand(P0, &[U_S_S_DEFIANT_TOUGH_LITTLE_SHIP])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, BEAR_CUB])
        .build();
    let s = play(&s, P0, &U_S_S_DEFIANT_TOUGH_LITTLE_SHIP, vec![]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(count_of(&none, P1, &SOL_RING), 1);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    for card in [SOL_RING, GLORIOUS_ANTHEM] {
        let done = resolve_top(&choose_targets(&s, P0, vec![obj(bf(&s, P1, &card))]));
        assert_eq!(count_of(&done, P1, &card), 0);
    }
}

/// U.S.S. Enterprise-C: "When U.S.S. Enterprise-C enters or dies, you may
/// discard your hand. If you do, draw a card for each card discarded this
/// way."
#[test]
fn enterprise_c_enters_and_replaces_your_hand() {
    becomes_a_creature_at(
        &U_S_S_ENTERPRISE_C_TIME_TOSSED,
        3,
        (6, 6),
        &[Keyword::Flying],
    );
    let position = |hand: &[OracleId]| {
        colorless(Scenario::new(), 5)
            .hand(P0, &[U_S_S_ENTERPRISE_C_TIME_TOSSED])
            .hand(P0, hand)
            .unknown_library(P0, 5)
            .build()
    };
    let s = position(&[SHOCK, FOREST]);
    let s = resolve_top(&play(&s, P0, &U_S_S_ENTERPRISE_C_TIME_TOSSED, vec![]));
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &SHOCK).is_some());
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).graveyard.len(), 2);
    assert_eq!(yes.player(P0).hand.len(), 2);
    assert_eq!(yes.player(P0).library.len(), 3);
    // Ruling: an empty hand may be discarded too, for nothing.
    let s = position(&[]);
    let s = resolve_top(&play(&s, P0, &U_S_S_ENTERPRISE_C_TIME_TOSSED, vec![]));
    let s = match s.pending {
        Some(_) => option(&s, P0, 1),
        None => s,
    };
    assert_eq!(s.player(P0).library.len(), 5);
}

/// U.S.S. Enterprise-C "dies" when it's put into a graveyard from the
/// battlefield, a creature or not (rule 700.4).
#[test]
fn enterprise_c_dies_and_replaces_your_hand() {
    for n in [0, 3] {
        let s = Scenario::new()
            .battlefield(P0, &[U_S_S_ENTERPRISE_C_TIME_TOSSED])
            .counters(P0, &U_S_S_ENTERPRISE_C_TIME_TOSSED, charge(), n)
            .hand(P0, &[SHATTER, FOREST])
            .mana(P0, ManaType::Red, 2)
            .unknown_library(P0, 5)
            .build();
        let ship = bf(&s, P0, &U_S_S_ENTERPRISE_C_TIME_TOSSED);
        let s = play(&s, P0, &SHATTER, vec![obj(ship)]);
        assert_eq!(count_of(&s, P0, &U_S_S_ENTERPRISE_C_TIME_TOSSED), 0);
        let s = option(&resolve_top(&s), P0, 1);
        assert_eq!(s.player(P0).library.len(), 4);
        assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    }
}

fn farragut() -> GameState {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[U_S_S_FARRAGUT_BOLD_EXPLORER, WASTES, WASTES, MOUNTAIN],
        )
        .hand(P0, &[FOREST, SERRA_ANGEL, SHOCK, LIGHTNING_BOLT])
        .library(P0, &[PLAINS, ISLAND])
        .unknown_library(P1, 5)
        .build();
    resolve_top(&play_land(&s, P0, &FOREST))
}

/// U.S.S. Farragut: "Landfall — ... you may put a creature card from your
/// hand onto the battlefield. That creature gains haste. At the beginning of
/// the next end step, put it on the bottom of your library. When you do, draw
/// a card."
#[test]
fn farragut_puts_a_creature_then_bottoms_it_and_draws() {
    becomes_a_creature_at(&U_S_S_FARRAGUT_BOLD_EXPLORER, 7, (4, 4), &[Keyword::Flying]);
    let s = farragut();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, &SERRA_ANGEL), 0);
    assert_eq!(
        s.player(P0).library.last().copied(),
        find_in_library(&s, P0, &SERRA_ANGEL)
    );
    assert_eq!(s.stack.len(), 1, "when you do");
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// U.S.S. Farragut: declined, nothing follows; and a creature that left the
/// battlefield isn't put anywhere, so no card is drawn.
#[test]
fn farragut_draws_only_if_the_creature_was_put_there() {
    let declined = choose(&farragut(), P0, vec![]);
    let end = |s: &GameState| {
        resolve_stack(&advance_until(s, |s| {
            s.turn.step == Step::End && s.priority.is_some()
        }))
    };
    let declined = end(&declined);
    assert_eq!(declined.player(P0).library.len(), 2);
    assert_eq!(declined.player(P0).hand.len(), 3);

    let s = farragut();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let mut s = choose(&s, P0, vec![angel]);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    s.object_mut(angel).unwrap().damage = 1;
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(angel)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = end(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 2, "no card drawn");
}

/// U.S.S. Prometheus: "4+ | Flying. 8+ | Whenever U.S.S. Prometheus deals
/// combat damage to an opponent, it deals that much damage to each other
/// opponent": in a two-player game, to nobody.
#[test]
fn prometheus_hits_no_other_opponent_in_a_two_player_game() {
    becomes_a_creature_at(&U_S_S_PROMETHEUS_PROTOTYPE, 4, (6, 6), &[Keyword::Flying]);
    for (n, triggers) in [(7, 0), (8, 1)] {
        let s = ship_with(&U_S_S_PROMETHEUS_PROTOTYPE, n).build();
        let ship = bf(&s, P0, &U_S_S_PROMETHEUS_PROTOTYPE);
        assert_eq!(pt(&s, ship), (6, 6));
        let s = combat_damage_dealt(&attack(&s, P0, &[ship], P1));
        assert_eq!(s.stack.len(), triggers);
        let s = resolve_stack(&s);
        assert_eq!(s.player(P1).life, 14, "not dealt twice");
        assert_eq!(s.player(P0).life, 20);
    }
}

/// U.S.S. Stargazer: "Picard Maneuver — Whenever U.S.S. Stargazer attacks,
/// create a tapped and attacking 4/3 colorless Spacecraft Illusion artifact
/// creature token with flying. Exile that token at end of combat."
#[test]
fn stargazer_makes_an_attacking_illusion_until_end_of_combat() {
    becomes_a_creature_at(
        &U_S_S_STARGAZER_HERE_AND_THERE,
        6,
        (4, 3),
        &[Keyword::Flying],
    );
    let s = ship_with(&U_S_S_STARGAZER_HERE_AND_THERE, 6).build();
    let ship = bf(&s, P0, &U_S_S_STARGAZER_HERE_AND_THERE);
    let s = resolve_top(&attack(&s, P0, &[ship], P1));
    let illusions = tokens(&s, P0, "Spacecraft Illusion Token");
    assert_eq!(illusions.len(), 1);
    let token = illusions[0];
    assert!(s.object(token).unwrap().tapped);
    assert_eq!(pt(&s, token), (4, 3));
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(s.stack.is_empty(), "the token wasn't declared: no trigger");
    let s = combat_damage_dealt(&s);
    assert_eq!(s.player(P1).life, 12);
    let s = resolve_stack(&advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority.is_some()
    }));
    assert!(tokens(&s, P0, "Spacecraft Illusion Token").is_empty());
}

/// U.S.S. Enterprise-C: a card with madness, exiled as it's discarded, was
/// discarded this way all the same (rule 702.35a).
#[test]
fn enterprise_c_counts_a_discard_that_went_to_exile() {
    let s = colorless(Scenario::new(), 5)
        .hand(P0, &[U_S_S_ENTERPRISE_C_TIME_TOSSED, FIERY_TEMPER, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &U_S_S_ENTERPRISE_C_TIME_TOSSED, vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_graveyard(P0, &FIERY_TEMPER).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// U.S.S. Defiant, Mirror Migrant: gone itself before its trigger resolves,
/// the target phases out alone (rule 608.2h).
#[test]
fn defiant_mirror_migrant_gone_still_phases_out_the_target() {
    let s = colorless(Scenario::new(), 6)
        .hand(P0, &[U_S_S_DEFIANT_MIRROR_MIGRANT, SMASH_TO_SMITHEREENS])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &U_S_S_DEFIANT_MIRROR_MIGRANT, vec![]);
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let ship = bf(&s, P0, &U_S_S_DEFIANT_MIRROR_MIGRANT);
    let s = play(&s, P0, &SMASH_TO_SMITHEREENS, vec![obj(ship)]);
    let s = resolve_top(&s);
    assert!(gone(&s, bear));
    assert!(
        s.find_in_graveyard(P0, &U_S_S_DEFIANT_MIRROR_MIGRANT)
            .is_some()
    );
}
