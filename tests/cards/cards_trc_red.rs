//! Behaviour tests for the red Star Trek Commander (TRC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn red(scenario: Scenario, n: u32) -> Scenario {
    scenario.mana(P0, ManaType::Red, n)
}

fn count_of(s: &GameState, player: PlayerId, card: &OracleId) -> usize {
    s.find_all_on_battlefield(player, card).len()
}

fn tapped_treasures(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Treasure Token" && o.tapped)
        .count()
}

/// P0's permanents, at their declare attackers.
fn attacking_with(cards: &[OracleId]) -> Scenario {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, cards)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    })
}

/// Defense Force Aggressor: a 2/1 Klingon Warrior; Warship Flight Crew: a 2/2
/// Klingon Pilot. Neither has rules text.
#[test]
fn vanilla_klingons() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFENSE_FORCE_AGGRESSOR, WARSHIP_FLIGHT_CREW])
        .build();
    let aggressor = bf(&s, P0, &DEFENSE_FORCE_AGGRESSOR);
    let crew = bf(&s, P0, &WARSHIP_FLIGHT_CREW);
    assert_eq!(pt(&s, aggressor), (2, 1));
    assert_eq!(pt(&s, crew), (2, 2));
    let has = |id, t: &str| s.characteristics(id).unwrap().has_subtype(t);
    assert!(has(aggressor, "Klingon") && has(aggressor, "Warrior"));
    assert!(has(crew, "Klingon") && has(crew, "Pilot") && !has(crew, "Warrior"));
}

/// Mek'leth Berserker: a 4/3 with menace.
#[test]
fn mekleth_berserker_has_menace() {
    let s = attacking_with(&[MEKLETH_BERSERKER])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .build();
    let berserker = bf(&s, P0, &MEKLETH_BERSERKER);
    assert_eq!(pt(&s, berserker), (4, 3));
    let s = to_declare_blockers(&attack(&s, P0, &[berserker], P1));
    let (giant, wurm) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &CRAW_WURM));
    assert!(try_declare_blocks(&s, P1, &[(giant, berserker)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, berserker), (wurm, berserker)]).is_ok());
}

/// Direct Hit: "Direct Hit deals 5 damage to target creature."
#[test]
fn direct_hit_deals_five_to_a_creature() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[DIRECT_HIT])
        .battlefield(P1, &[SERRA_ANGEL, CRAW_WURM])
        .build();
    let cast_at = |t| try_cast(&s, P0, &DIRECT_HIT, vec![t], Payment::from_pool());
    assert!(cast_at(Target::Player(P1)).is_err());
    let killed = resolve_top(&cast_at(obj(bf(&s, P1, &SERRA_ANGEL))).unwrap());
    assert_eq!(count_of(&killed, P1, &SERRA_ANGEL), 0);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let hurt = resolve_top(&cast_at(obj(wurm)).unwrap());
    assert_eq!(count_of(&hurt, P1, &CRAW_WURM), 0, "toughness 4");
}

/// Gin'tak Charge: "Gin'tak Charge deals 2 damage to any target."
#[test]
fn gintak_charge_deals_two_to_anything() {
    let s = red(Scenario::new(), 1)
        .hand(P0, &[GINTAK_CHARGE])
        .battlefield(P1, &[BEAR_CUB, CHANDRA_NALAAR])
        .build();
    let at = |t| play(&s, P0, &GINTAK_CHARGE, vec![t]);
    assert_eq!(at(Target::Player(P1)).player(P1).life, 18);
    assert_eq!(count_of(&at(obj(bf(&s, P1, &BEAR_CUB))), P1, &BEAR_CUB), 0);
    let chandra = bf(&s, P1, &CHANDRA_NALAAR);
    let hit = at(obj(chandra));
    assert_eq!(
        hit.object(chandra).unwrap().counter(&CounterKind::Loyalty),
        4
    );
}

/// Gagh Slinger: "Klingon spells and Warrior spells you cast cost {1} less to
/// cast": a spell that's both costs {1} less, not {2} (ruling), and the
/// reduction doesn't reach coloured mana.
#[test]
fn gagh_slinger_makes_klingons_and_warriors_cheaper() {
    let castable = |card: &OracleId, mana| {
        let s = red(Scenario::new(), mana)
            .battlefield(P0, &[GAGH_SLINGER])
            .hand(P0, std::slice::from_ref(card))
            .build();
        try_cast(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    // {1}{R}, a Klingon Pilot.
    assert!(castable(&WARSHIP_FLIGHT_CREW, 1));
    // {2}{R}, both a Klingon and a Warrior.
    assert!(castable(&GAGH_SLINGER, 2) && !castable(&GAGH_SLINGER, 1));
    // {R}.
    assert!(!castable(&DEFENSE_FORCE_AGGRESSOR, 0));
    // {3}{R}, neither.
    assert!(castable(&HILL_GIANT, 4) && !castable(&HILL_GIANT, 3));
}

/// Gagh Slinger: "Whenever another Klingon or Warrior you control enters,
/// this creature deals 1 damage to each opponent."
#[test]
fn gagh_slinger_damages_as_klingons_and_warriors_enter() {
    let entering = |card: &OracleId| {
        let s = red(Scenario::new(), 7)
            .battlefield(P0, &[GAGH_SLINGER])
            .hand(P0, std::slice::from_ref(card))
            .build();
        let s = resolve_stack(&play(&s, P0, card, vec![]));
        assert_eq!(s.player(P0).life, 20);
        20 - s.player(P1).life
    };
    assert_eq!(entering(&WARSHIP_FLIGHT_CREW), 1);
    assert_eq!(entering(&DEFENSE_FORCE_AGGRESSOR), 1, "both, once");
    assert_eq!(entering(&HILL_GIANT), 0);
    // Not itself: a lone Slinger entering does nothing.
    let s = red(Scenario::new(), 3).hand(P0, &[GAGH_SLINGER]).build();
    let s = resolve_stack(&play(&s, P0, &GAGH_SLINGER, vec![]));
    assert_eq!(s.player(P1).life, 20);
}

/// Gnarling Targ: "Whenever you attack, Klingons and Warriors you control get
/// +2/+0 and gain trample until end of turn", whether or not it attacks, and
/// those that don't attack too; not the Boar itself.
#[test]
fn gnarling_targ_pumps_klingons_and_warriors_when_you_attack() {
    let s = attacking_with(&[
        GNARLING_TARG,
        WARSHIP_FLIGHT_CREW,
        MEKLETH_BERSERKER,
        BEAR_CUB,
    ])
    .battlefield(P1, &[WARSHIP_FLIGHT_CREW])
    .build();
    let id = |p, c: &OracleId| bf(&s, p, c);
    let targ = id(P0, &GNARLING_TARG);
    assert!(s.has_keyword(targ, Keyword::Trample));
    let a = attack(&s, P0, &[id(P0, &BEAR_CUB), id(P0, &MEKLETH_BERSERKER)], P1);
    assert_eq!(a.stack.len(), 1, "once for the attack");
    let a = resolve_top(&a);
    let trample = |c: ObjectId| a.has_keyword(c, Keyword::Trample);
    let crew = id(P0, &WARSHIP_FLIGHT_CREW);
    assert_eq!(pt(&a, crew), (4, 2));
    assert_eq!(pt(&a, id(P0, &MEKLETH_BERSERKER)), (6, 3));
    assert!(trample(crew) && trample(id(P0, &MEKLETH_BERSERKER)));
    assert_eq!(pt(&a, targ), (4, 5));
    assert_eq!(pt(&a, id(P0, &BEAR_CUB)), (2, 2));
    assert!(!trample(id(P0, &BEAR_CUB)));
    assert_eq!(pt(&a, id(P1, &WARSHIP_FLIGHT_CREW)), (2, 2));
    let next = advance_until(&a, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(pt(&next, crew), (2, 2));
    assert!(!next.has_keyword(crew, Keyword::Trample));
}

/// Grilka: "When Grilka enters, gain control of target creature an opponent
/// controls until end of turn. Untap it. Until end of turn, it gains trample,
/// haste, and 'Whenever this creature deals combat damage to a player, create
/// that many tapped Treasure tokens.'"
#[test]
fn grilka_steals_a_creature_that_makes_treasures() {
    let s = red(Scenario::new(), 6)
        .hand(P0, &[GRILKA_WIDOWED_WARRIOR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[CRAW_WURM])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &GRILKA_WIDOWED_WARRIOR, vec![]);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one an opponent controls"
    );
    let wurm = bf(&s, P1, &CRAW_WURM);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(wurm)]));
    let stolen = s.object(wurm).unwrap();
    assert_eq!(stolen.controller, P0);
    assert!(!stolen.tapped);
    assert!(s.has_keyword(wurm, Keyword::Haste) && s.has_keyword(wurm, Keyword::Trample));
    // Blocked by the 3/3, the 6/4 tramples over for 3.
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[wurm], P1));
    let s = block(&s, P1, giant, wurm);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&s);
    assert_eq!(tapped_treasures(&s, P0), 3, "yours, as many as the damage");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.object(wurm).unwrap().controller, P1);
    assert!(!s.has_keyword(wurm, Keyword::Trample));
    assert!(s.abilities_of(wurm).is_empty(), "the granted ability ended");
}

/// Kirk, Enterprising Captain: "Whenever Kirk attacks while creatures you
/// control have total power 8 or greater, exile the top card of your library.
/// You may play that card this turn."
#[test]
fn kirk_enterprising_captain_needs_total_power_eight() {
    let position = |other: OracleId| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KIRK_ENTERPRISING_CAPTAIN, other, MOUNTAIN])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, PLAINS, ISLAND])
            .unknown_library(P1, 5)
            .build()
    };
    // 4 + 3 = 7.
    let s = position(HILL_GIANT);
    let kirk = bf(&s, P0, &KIRK_ENTERPRISING_CAPTAIN);
    assert!(s.has_keyword(kirk, Keyword::Menace));
    let all = [kirk, bf(&s, P0, &HILL_GIANT)];
    assert!(attack(&s, P0, &all, P1).stack.is_empty());
    // 4 + 4 = 8, whether or not the other attacks; but Kirk must.
    let s = position(SERRA_ANGEL);
    let kirk = bf(&s, P0, &KIRK_ENTERPRISING_CAPTAIN);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert!(attack(&s, P0, &[angel], P1).stack.is_empty());
    let s = attack(&s, P0, &[kirk], P1);
    assert_eq!(s.stack.len(), 1);
    // Ruling: judged as attackers are declared, not as it resolves.
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(kirk)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert_eq!(count_of(&s, P0, &KIRK_ENTERPRISING_CAPTAIN), 0);
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    // Ruling: a land only in a main phase.
    let playing = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(playing(&s).is_err(), "during combat");
    let main = after_combat(&s);
    assert_eq!(count_of(&playing(&main).unwrap(), P0, &FOREST), 1);
    let later = advance_until(&main, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    assert!(playing(&later).is_err(), "only this turn");
}

/// Klingon Strike Force: trample, haste, "When this creature dies, it deals 2
/// damage to each opponent."
#[test]
fn klingon_strike_force_deals_two_when_it_dies() {
    let s = red(Scenario::new(), 3)
        .battlefield(P0, &[KLINGON_STRIKE_FORCE])
        .hand(P0, &[DIRECT_HIT])
        .build();
    let force = bf(&s, P0, &KLINGON_STRIKE_FORCE);
    assert_eq!(pt(&s, force), (5, 5));
    assert!(s.has_keyword(force, Keyword::Trample) && s.has_keyword(force, Keyword::Haste));
    let s = resolve_stack(&play(&s, P0, &DIRECT_HIT, vec![obj(force)]));
    assert_eq!(count_of(&s, P0, &KLINGON_STRIKE_FORCE), 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Kruge: "Whenever Kruge attacks, attacking Klingons you control get +1/+1
/// until end of turn", Kruge included.
#[test]
fn kruge_pumps_attacking_klingons() {
    let s = attacking_with(&[
        KRUGE_GENESIS_SEEKER,
        WARSHIP_FLIGHT_CREW,
        MEKLETH_BERSERKER,
        BEAR_CUB,
    ])
    .build();
    let id = |c: &OracleId| bf(&s, P0, c);
    let (kruge, crew, cub) = (
        id(&KRUGE_GENESIS_SEEKER),
        id(&WARSHIP_FLIGHT_CREW),
        id(&BEAR_CUB),
    );
    assert!(attack(&s, P0, &[crew], P1).stack.is_empty(), "Kruge must");
    let a = resolve_top(&attack(&s, P0, &[kruge, crew, cub], P1));
    assert_eq!(pt(&a, kruge), (3, 3));
    assert_eq!(pt(&a, crew), (3, 3));
    assert_eq!(pt(&a, cub), (2, 2), "not a Klingon");
    assert_eq!(pt(&a, id(&MEKLETH_BERSERKER)), (4, 3), "not attacking");
}

/// P0 attacks as told with a Bear and a Giant (`Some(true)` the player,
/// `Some(false)` their planeswalker), then reaches the second main phase.
fn attacked(cards: &[OracleId], hand: &[OracleId], who: [Option<bool>; 2]) -> GameState {
    let s = attacking_with(&[BEAR_CUB, HILL_GIANT])
        .battlefield(P0, cards)
        .hand(P0, hand)
        .battlefield(P1, &[CHANDRA_NALAAR])
        .build();
    let chandra = bf(&s, P1, &CHANDRA_NALAAR);
    let creatures = [bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT)];
    let attackers = creatures
        .into_iter()
        .zip(who)
        .filter_map(|(attacker, who)| {
            who.map(|player| AttackDeclaration {
                attacker,
                target: if player {
                    AttackTarget::Player(P1)
                } else {
                    AttackTarget::Planeswalker(chandra)
                },
            })
        })
        .collect();
    after_combat(&act(
        &s,
        GameAction::declare_attackers(P0, attackers).build(),
    ))
}

/// Own the Day: "Battlefront — This spell costs {1} less to cast for each
/// opponent you attacked this turn": once however many creatures attacked,
/// and not for a planeswalker alone (rulings).
#[test]
fn own_the_day_costs_less_for_each_opponent_attacked() {
    let castable = |who, lands: usize| {
        let s = attacked(&vec![MOUNTAIN; lands], &[OWN_THE_DAY], who);
        let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
        try_cast(&s, P0, &OWN_THE_DAY, vec![], Payment::tap(&mountains)).is_ok()
    };
    assert!(castable([None, None], 6));
    assert!(!castable([None, None], 5));
    assert!(castable([Some(true), None], 5));
    assert!(castable([Some(true), Some(true)], 5));
    assert!(!castable([Some(true), Some(true)], 4), "one opponent");
    assert!(!castable([Some(false), None], 5), "a planeswalker");
    assert!(castable([Some(false), Some(true)], 5), "both");
}

/// Own the Day: "Untap all creatures that attacked this turn. After this main
/// phase, there is an additional combat phase followed by an additional main
/// phase."
#[test]
fn own_the_day_untaps_attackers_and_adds_a_combat() {
    let mut cards = vec![MOUNTAIN; 5];
    cards.push(SOL_RING);
    let s = attacked(&cards, &[OWN_THE_DAY], [Some(true), None]);
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let mut s = s;
    s.object_mut(giant).unwrap().tapped = true;
    assert!(s.object(cub).unwrap().tapped);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OWN_THE_DAY,
        vec![],
        Payment::tap(&mountains),
    ));
    assert!(!s.object(cub).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped, "it didn't attack");
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.number, 1);
    let s = after_combat(&attack(&s, P0, &[cub], P1));
    assert_eq!(s.turn.number, 1, "an additional main phase");
    assert_eq!(s.player(P1).life, 16);
}

/// The Beacon of Kahless: "{T}: Add one mana of any color. Battlefront — {T}:
/// Choose a color. Add an amount of mana of that color equal to the number of
/// opponents you attacked this turn."
#[test]
fn beacon_of_kahless_counts_opponents_attacked() {
    let adds = |s: &GameState, i| {
        let beacon = bf(s, P0, &THE_BEACON_OF_KAHLESS);
        activate_for_mana(s, P0, beacon, i, Payment::default(), ManaType::Blue)
            .map_or(0, |s| s.player(P0).mana_pool.get(ManaType::Blue))
    };
    let after = |who| attacked(&[THE_BEACON_OF_KAHLESS], &[], who);
    let idle = after([None, None]);
    assert_eq!((adds(&idle, 0), adds(&idle, 1)), (1, 0));
    assert_eq!(adds(&after([Some(true), None]), 1), 1);
    assert_eq!(adds(&after([Some(true), Some(true)]), 1), 1, "one opponent");
    assert_eq!(adds(&after([Some(false), None]), 1), 0, "a planeswalker");
    // An opponent's attack on you isn't yours on them.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_BEACON_OF_KAHLESS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &BEAR_CUB)], P0);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!((adds(&s, 0), adds(&s, 1)), (1, 0));
}

/// Qo'noS Quartermaster: "Menace. Whenever this creature attacks, add one
/// mana of any color. Until end of turn, you don't lose this mana as steps
/// and phases end." Not a mana ability: it uses the stack (ruling).
#[test]
fn qonos_quartermaster_adds_lasting_mana() {
    let s = attacking_with(&[QONOS_QUARTERMASTER]).build();
    let id = bf(&s, P0, &QONOS_QUARTERMASTER);
    assert!(s.has_keyword(id, Keyword::Menace));
    let s = attack(&s, P0, &[id], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player: P0, .. }) = &s.pending else {
        panic!("a color to choose: {:?}", s.pending);
    };
    let pools: Vec<u32> = (0..5)
        .map(|i| {
            let s = after_combat(&option(&s, P0, i));
            assert_eq!(s.player(P0).mana_pool.total(), 1);
            let next = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
            assert_eq!(next.player(P0).mana_pool.total(), 0, "only this turn");
            s.player(P0).mana_pool.get(ManaType::Colorless)
        })
        .collect();
    assert_eq!(pools, vec![0; 5], "each option a color");
}

/// Ro Laren: "Seek out — Whenever you draw your second card each turn, Ro
/// Laren deals 2 damage to each opponent."
#[test]
fn ro_laren_deals_two_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[RO_LAREN_DOUBLE_AGENT])
        .hand(P0, &[DIVINATION, DIVINATION])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 10)
        .build();
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(s.player(P1).life, 18, "the third and fourth don't");
    assert_eq!(s.player(P0).life, 20);
}

/// Ro Laren: "{1}, {T}, Discard a card: Draw a card."
#[test]
fn ro_laren_discards_to_draw() {
    let s = red(Scenario::new(), 1)
        .battlefield(P0, &[RO_LAREN_DOUBLE_AGENT])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let ro = bf(&s, P0, &RO_LAREN_DOUBLE_AGENT);
    let i = ability_index(&s, ro, "Discard a card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, ro, i, vec![], payment).unwrap();
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "a cost");
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P1).life, 20, "the first draw");
}

/// Rom and Leeta: "Seek out — Whenever you draw your second card each turn,
/// create two tapped Treasure tokens", even if they came after the first
/// (ruling).
#[test]
fn rom_and_leeta_make_treasures_on_the_second_draw() {
    let s = Scenario::new()
        .hand(P0, &[OPT, OPT, ROM_AND_LEETA_UNLIKELY_PAIR])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 10)
        .build();
    let opt = |s: &GameState| {
        let blue = Payment::from_pool();
        let s = resolve_top(&cast(s, P0, &OPT, vec![], blue));
        resolve_stack(&keep_all(&s))
    };
    let s = opt(&s);
    let s = play(&s, P0, &ROM_AND_LEETA_UNLIKELY_PAIR, vec![]);
    assert_eq!(tapped_treasures(&s, P0), 0);
    let s = opt(&s);
    assert_eq!(tapped_treasures(&s, P0), 2);
}

/// P1's next declare attackers.
fn their_attack(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Galvanizing Tenor: menace; "Battlefront — Whenever this creature attacks,
/// goad up to X target creatures, where X is the number of opponents you
/// attacked this turn."
#[test]
fn galvanizing_tenor_goads_a_creature_for_the_opponent_attacked() {
    let s = attacking_with(&[GALVANIZING_TENOR])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let tenor = bf(&s, P0, &GALVANIZING_TENOR);
    assert!(s.has_keyword(tenor, Keyword::Menace));
    let [giant, angel] = [&HILL_GIANT, &SERRA_ANGEL].map(|c| bf(&s, P1, c));
    let s = attack(&s, P0, &[tenor], P1);
    let two = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(giant), obj(angel)],
    };
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err(), "one opponent");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.goaders(giant), vec![P0]);
    assert!(s.goaders(angel).is_empty());
    let s = their_attack(&s);
    assert!(try_declare_attack(&s, P1, &[angel], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

/// Ruling: battlefront doesn't count an opponent only whose planeswalker you
/// attacked.
#[test]
fn galvanizing_tenor_goads_nothing_after_attacking_a_planeswalker() {
    let s = attacking_with(&[GALVANIZING_TENOR])
        .battlefield(P1, &[CHANDRA_NALAAR, HILL_GIANT])
        .build();
    let attack = vec![AttackDeclaration {
        attacker: bf(&s, P0, &GALVANIZING_TENOR),
        target: AttackTarget::Planeswalker(bf(&s, P1, &CHANDRA_NALAAR)),
    }];
    let s = act(&s, GameAction::declare_attackers(P0, attack).build());
    let giant = bf(&s, P1, &HILL_GIANT);
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let one = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(giant)],
        };
        assert!(apply(&s, one, &ApplyFlags::NONE).is_err());
    }
    assert!(s.goaders(giant).is_empty());
}

/// Kang: "choose target creature an opponent controls. Kang and that
/// creature are goaded for as long as you control Kang."
#[test]
fn kang_and_a_creature_are_goaded_while_you_control_him() {
    let s = red(Scenario::new(), 7)
        .hand(P0, &[KANG_SUSPICIOUS_CAPTAIN, HARMLESS_OFFERING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &KANG_SUSPICIOUS_CAPTAIN, vec![]);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err(), "an opponent's");
    let chosen = choose_targets(&s, P0, vec![obj(giant)]);
    let kang = bf(&s, P0, &KANG_SUSPICIOUS_CAPTAIN);
    let goaded = resolve_top(&chosen);
    assert_eq!(goaded.goaders(giant), vec![P0]);
    assert_eq!(goaded.goaders(kang), vec![P0]);
    // Two turns later it lasts still.
    let theirs = their_attack(&goaded);
    assert!(try_declare_attack(&theirs, P1, &[], P0).is_err());
    let mine = advance_until(&attack(&theirs, P1, &[giant], P0), |s| {
        s.pending.is_some() || !s.stack.is_empty()
    });
    assert!(matches!(
        mine.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    // Another player controls him: it ends for both.
    let lost = give_away(&goaded, P0, kang);
    assert!(lost.goaders(giant).is_empty() && lost.goaders(kang).is_empty());
    // Rule 611.2b: gone before the ability resolved, it never starts.
    let kill = CardDefinition::instant(OracleId::new("Kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let chosen = Scenario::new().card_in_hand(P0, kill).add_to(&chosen);
    let never = resolve_stack(&play(&chosen, P0, &OracleId::new("Kill"), vec![obj(kang)]));
    assert!(never.stack.is_empty() && never.goaders(giant).is_empty());
}

/// Kang: "Whenever one or more goaded creatures attack, put a +1/+1 counter
/// on target creature you control": once, whoever attacks with them.
#[test]
fn kang_grows_a_creature_when_goaded_creatures_attack() {
    let counters = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    for goaded in [true, false] {
        let s = attacking_with(&[KANG_SUSPICIOUS_CAPTAIN, GRIZZLY_BEARS, HILL_GIANT]).card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("Taunt"), "Taunt", "{0}").spell(
                vec![TargetSpec::creature(), TargetSpec::creature()],
                Effect::goad(Objects::EachTarget),
            ),
        );
        let s = s.step(Step::PrecombatMain).build();
        let [kang, bears, giant] =
            [&KANG_SUSPICIOUS_CAPTAIN, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
        let s = if goaded {
            play(
                &s,
                P0,
                &OracleId::new("Taunt"),
                vec![obj(bears), obj(giant)],
            )
        } else {
            s
        };
        let s = attack(&to_declare_attackers(&s), P0, &[bears, giant], P1);
        if !goaded {
            assert!(s.pending.is_none() && s.stack.is_empty());
            continue;
        }
        let s = choose_targets(&s, P0, vec![obj(kang)]);
        assert_eq!(s.stack.len(), 1, "one or more");
        assert_eq!(counters(&resolve_top(&s), kang), 1);
    }
}

/// Koloth: "At the beginning of your end step, each player creates two 1/1
/// white Tribble creature tokens. All Tribbles get +1/+0 and are goaded."
#[test]
fn koloth_gives_each_player_two_goaded_tribbles() {
    let s = Scenario::new()
        .battlefield(P0, &[KOLOTH_TRIBBLE_HUNTER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    let tribbles = |s: &GameState, player| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == player && o.card.name == "Tribble Token")
            .map(|o| o.id)
            .collect()
    };
    let (ours, theirs) = (tribbles(&s, P0), tribbles(&s, P1));
    assert_eq!((ours.len(), theirs.len()), (2, 2));
    for id in ours.iter().chain(&theirs) {
        assert_eq!(pt(&s, *id), (2, 1));
        assert_eq!(s.goaders(*id), vec![P0]);
    }
    assert!(s.goaders(bf(&s, P1, &HILL_GIANT)).is_empty());
    let s = their_attack(&s);
    assert!(try_declare_attack(&s, P1, &theirs[..1], P0).is_err());
    let s = to_declare_blockers(&attack(&s, P1, &theirs, P0));
    assert!(try_declare_blocks(&s, P0, &[(ours[0], theirs[0])]).is_err());
}

/// Ferocious Colonist: double strike and melee.
#[test]
fn ferocious_colonist_has_melee() {
    let s = attacking_with(&[FEROCIOUS_COLONIST]).build();
    let it = s.find_on_battlefield(P0, &FEROCIOUS_COLONIST).unwrap();
    let s = resolve_stack(&attack(&s, P0, &[it], P1));
    assert_eq!((s.power(it), s.toughness(it)), (Some(1), Some(2)));
    let s = after_combat(&s);
    assert_eq!(s.player(P1).life, 18, "one, twice");
}

/// Glory to the Empire!: one opponent, one Klingon Warrior with haste, and
/// melee for each creature you control.
#[test]
fn glory_to_the_empire_gives_melee() {
    let s = red(
        Scenario::new()
            .hand(P0, &[GLORY_TO_THE_EMPIRE])
            .battlefield(P0, &[BEAR_CUB]),
        6,
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &GLORY_TO_THE_EMPIRE, vec![]));
    let klingons: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect();
    let [klingon] = klingons[..] else {
        panic!("one token")
    };
    assert!(s.has_keyword(klingon, Keyword::Haste));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[klingon, cub], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!((s.power(klingon), s.toughness(klingon)), (Some(3), Some(2)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}
