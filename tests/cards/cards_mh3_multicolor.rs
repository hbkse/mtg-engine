//! Modern Horizons 3 (MH3) multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn stunned(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn with_energy(mut s: GameState, n: u32) -> GameState {
    s.player_mut(P0).set_energy(n);
    s
}

/// Attacks P1 with these creatures of P0's, from the main phase.
fn swing(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(&to_declare_attackers(s), P0, attackers, P1)
}

fn count_of(s: &GameState, player: PlayerId, card: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
        .count()
}

fn waiting(s: &GameState) -> bool {
    s.pending.is_some()
}

/// Conduit Goblin: "another target creature"; {E} paid or not.
#[test]
fn conduit_goblin_hastens_another_creature_for_an_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_GOBLIN, GRIZZLY_BEARS])
        .build();
    let s = with_energy(s, 2);
    let goblin = bf(&s, P0, &CONDUIT_GOBLIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, waiting);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert!(!may_target(&s, vec![Target::Object(goblin)]), "another");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 1);
    assert_eq!(pt(&paid, bears), (3, 2));
    assert!(paid.has_keyword(bears, Keyword::Haste));
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 2);
    assert_eq!(pt(&declined, bears), (2, 2));
    assert!(!declined.has_keyword(bears, Keyword::Haste));
}

/// Cranial Ram: the Germ gets +X/+1, the Ram counting itself.
#[test]
fn cranial_ram_counts_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[CRANIAL_RAM])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&play(&s, P0, &CRANIAL_RAM, vec![]));
    let germ = s.find_on_battlefield(P0, &token_ids::GERM).unwrap();
    assert_eq!(pt(&s, germ), (2, 1));
}

/// Cursed Wombat: each permanent has its own instance, once each turn; a
/// second Wombat gives a second instance (ruling).
#[test]
fn cursed_wombat_adds_one_counter_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_WOMBAT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BATTLEGROWTH, BATTLEGROWTH, BATTLEGROWTH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let grow =
        |s: &GameState, on: ObjectId| settle(&play(s, P0, &BATTLEGROWTH, vec![Target::Object(on)]));
    let s = grow(&s, bears);
    assert_eq!(plus(&s, bears), 2);
    let s = grow(&s, bears);
    assert_eq!(plus(&s, bears), 3, "only once each turn");
    let s = grow(&s, giant);
    assert_eq!(plus(&s, giant), 1, "permanents you control");
}

#[test]
fn cursed_wombats_each_grant_an_instance_and_adapt() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_WOMBAT, CURSED_WOMBAT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Green, 4)
        .build();
    let wombat = bf(&s, P0, &CURSED_WOMBAT);
    let i = ability_index(&s, wombat, "Adapt 2");
    let s = settle(&activate(&s, P0, wombat, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, wombat), 4, "two, then one from each instance");
    let s = settle(&activate(&s, P0, wombat, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, wombat), 4, "it already has counters");
}

/// Cursed Wombat: "those abilities will still resolve as normal" after it
/// leaves; noncreature permanents have the ability too.
#[test]
fn cursed_wombat_granted_triggers_outlive_it() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_WOMBAT, GRIZZLY_BEARS])
        .hand(P0, &[BATTLEGROWTH, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wombat = bf(&s, P0, &CURSED_WOMBAT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &BATTLEGROWTH, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 1);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(wombat)]);
    assert!(s.find_on_battlefield(P0, &CURSED_WOMBAT).is_none());
    assert_eq!(plus(&settle(&s), bears), 2);
}

/// P0's 3/3 Cyclops, with this much {E}, is Murdered and its trigger resolves.
fn dying_cyclops(energy: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CYCLOPS_SUPERCONDUCTOR])
        .counters(P0, &CYCLOPS_SUPERCONDUCTOR, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = with_energy(s, energy);
    let cyclops = bf(&s, P0, &CYCLOPS_SUPERCONDUCTOR);
    // Prowess makes it 4/4 before it dies.
    settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cyclops)],
        Payment::from_pool(),
    ))
}

/// Cyclops Superconductor: the target is chosen for the reflexive trigger,
/// after paying; its power is as it last existed on the battlefield.
#[test]
fn cyclops_superconductor_dies_for_its_last_power() {
    let s = dying_cyclops(3);
    let s2 = option(&s, P0, 0);
    assert_eq!(s2.player(P0).energy(), 0);
    let s2 = settle(&choose_targets(&s2, P0, vec![Target::Player(P1)]));
    assert_eq!(s2.player(P1).life, 16);
    let declined = settle(&option(&s, P0, 1));
    assert_eq!(declined.player(P0).energy(), 3);
    assert_eq!(declined.player(P1).life, 20);
    // Too little {E} to pay.
    let s = dying_cyclops(2);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 20);
}

/// Expanding Ooze: the target is a modified creature, itself included.
#[test]
fn expanding_ooze_grows_a_modified_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPANDING_OOZE, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ooze = bf(&s, P0, &EXPANDING_OOZE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = swing(&s, &[ooze]);
    let Some(Decision::TriggerTargets { .. }) = s.pending else {
        panic!("{:?}", s.pending)
    };
    for unmodified in [ooze, bf(&s, P0, &HILL_GIANT)] {
        assert!(!may_target(&s, vec![Target::Object(unmodified)]));
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 2);
}

#[test]
fn faithful_watchdog_enters_with_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[FAITHFUL_WATCHDOG])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = play(&s, P0, &FAITHFUL_WATCHDOG, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &FAITHFUL_WATCHDOG)), (3, 3));
}

/// Chooses these targets for P0's pending trigger; whether they're legal.
fn may_target(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Genku, Future Shaper: each other nontoken permanent that leaves with it
/// is a trigger with another mode; a fourth does nothing (rulings).
#[test]
fn genku_makes_each_token_once_a_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GENKU_FUTURE_SHAPER,
                SOL_RING,
                FOREST,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[JOKULHAUPS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &JOKULHAUPS, vec![], Payment::from_pool()));
    for left in [vec![0, 1, 2], vec![0, 2], vec![0]] {
        match &s.pending {
            Some(Decision::TriggerMode { available, .. }) => assert_eq!(*available, left),
            // One mode left is no choice.
            None if left.len() == 1 => break,
            other => panic!("{other:?}"),
        }
        let mode = if left.len() == 3 {
            1
        } else {
            *left.last().unwrap()
        };
        s = option(&s, P0, mode);
    }
    let s = settle(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    let fox = s.find_on_battlefield(P0, &token_ids::FOX).unwrap();
    assert_eq!(pt(&s, fox), (2, 2));
    assert!(s.has_keyword(fox, Keyword::Vigilance));
    let moonfolk = s.find_on_battlefield(P0, &token_ids::MOONFOLK).unwrap();
    assert_eq!(pt(&s, moonfolk), (1, 2));
    assert!(s.has_keyword(moonfolk, Keyword::Flying));
    let rat = s
        .find_on_battlefield(P0, &token_ids::RAT_1_1_BLACK_LIFELINK)
        .unwrap();
    assert_eq!(pt(&s, rat), (1, 1));
    assert!(s.has_keyword(rat, Keyword::Lifelink));
}

/// Genku: a bounced land triggers it, and its other ability counts itself.
#[test]
fn genku_makes_a_fox_and_grows_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GENKU_FUTURE_SHAPER, FOREST])
        .hand(P0, &[BOOMERANG])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::White, 5)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 0));
    let fox = s.find_on_battlefield(P0, &token_ids::FOX).unwrap();
    let s = settle(&use_ability(&s, P0, &GENKU_FUTURE_SHAPER, "+1/+1", vec![]).unwrap());
    assert_eq!(pt(&s, fox), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GENKU_FUTURE_SHAPER)), (3, 6));
}

/// Genku: a token that leaves doesn't trigger it.
#[test]
fn genku_ignores_a_token_leaving() {
    let s = Scenario::new()
        .battlefield(P0, &[GENKU_FUTURE_SHAPER, FOREST])
        .hand(P0, &[BOOMERANG, BOOMERANG])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let bounce = |s: &GameState, id| {
        resolve_top(&cast(
            s,
            P0,
            &BOOMERANG,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let s = settle(&option(&bounce(&s, forest), P0, 0));
    let fox = s.find_on_battlefield(P0, &token_ids::FOX).unwrap();
    let s = bounce(&s, fox);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Golden-Tail Trainer: Equipment and Aura spells cost {X} less, other
/// spells don't; only generic mana is reduced.
#[test]
fn golden_tail_trainer_discounts_by_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_TAIL_TRAINER])
        .counters(P0, &GOLDEN_TAIL_TRAINER, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[VULSHOK_MORNINGSTAR, PACIFISM, SOL_RING])
        .mana(P0, ManaType::White, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // Vulshok Morningstar's {2} is free; Pacifism is {W}.
    let s = play(&s, P0, &VULSHOK_MORNINGSTAR, vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    let s = play(&s, P0, &PACIFISM, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
}

/// Golden-Tail Trainer: only the other modified creatures get +X/+X, X its
/// power as the ability resolves.
#[test]
fn golden_tail_trainer_pumps_other_modified_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_TAIL_TRAINER, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GOLDEN_TAIL_TRAINER, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let trainer = bf(&s, P0, &GOLDEN_TAIL_TRAINER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let forest = bf(&s, P0, &FOREST);
    let s = swing(&s, &[trainer]);
    let s = settle(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(trainer)],
        Payment::tap(&[forest]),
    ));
    assert_eq!(pt(&s, trainer), (5, 7), "not itself");
    assert_eq!(pt(&s, bears), (8, 8));
    assert_eq!(pt(&s, giant), (3, 3), "unmodified");
}

/// Horrid Shadowspinner: draw its power, then discard that many; or neither.
#[test]
fn horrid_shadowspinner_loots_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HORRID_SHADOWSPINNER])
        .hand(P0, &[ISLAND, SWAMP])
        .library(P0, &[SOL_RING, LIGHTNING_BOLT, FOREST])
        .build();
    let spinner = bf(&s, P0, &HORRID_SHADOWSPINNER);
    let s = settle(&swing(&s, &[spinner]));
    let declined = settle(&option(&s, P0, 0));
    assert_eq!(declined.player(P0).hand.len(), 2);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 4);
    let discarded = [ISLAND, SWAMP].map(|c| s.find_in_hand(P0, &c).unwrap());
    let s = settle(&choose(&s, P0, discarded.to_vec()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Imskir Iron-Eater: affinity, then X is half your artifacts rounded down;
/// the sacrificed artifact's mana value as damage.
#[test]
fn imskir_counts_artifacts_and_throws_them() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, ORNITHOPTER, ICY_MANIPULATOR])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[IMSKIR_IRON_EATER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = settle(&play(&s, P0, &IMSKIR_IRON_EATER, vec![]));
    assert_eq!(s.player(P0).mana_pool.total(), 4, "{{3}}{{B}}{{R}} paid");
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    let imskir = bf(&s, P0, &IMSKIR_IRON_EATER);
    let i = ability_index(&s, imskir, "Sacrifice an artifact");
    let icy = bf(&s, P0, &ICY_MANIPULATOR);
    let s = activate(
        &s,
        P0,
        imskir,
        i,
        vec![Target::Player(P1)],
        sacrificing(icy),
    )
    .unwrap();
    assert_eq!(settle(&s).player(P1).life, 16);
}

/// Invert Polarity: a won flip takes the spell, its new targets chosen then;
/// a lost one counters it.
#[test]
fn invert_polarity_steals_or_counters() {
    let (mut won, mut lost) = (false, false);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[LAVA_SPIKE])
            .hand(P1, &[INVERT_POLARITY])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 1)
            .build();
        let s = cast(
            &s,
            P0,
            &LAVA_SPIKE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let spike = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P0));
        let s = resolve_top(&cast(
            &s,
            P1,
            &INVERT_POLARITY,
            vec![Target::Object(spike)],
            Payment::from_pool(),
        ));
        if s.pending.is_some() {
            won = true;
            assert_eq!(s.stack[0].controller, P1);
            let s = settle(&choose_targets(&s, P1, vec![Target::Player(P0)]));
            assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
        } else {
            lost = true;
            assert!(s.stack.is_empty());
            assert!(s.find_in_graveyard(P0, &LAVA_SPIKE).is_some());
            assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
        }
    }
    assert!(won && lost, "both outcomes over 16 seeds");
}

/// Kudo: every other creature, the opponent's too, counters still applying.
#[test]
fn kudo_makes_everyone_else_a_bear() {
    let s = Scenario::new()
        .battlefield(P0, &[KUDO_KING_AMONG_BEARS, SHIVAN_DRAGON, SOL_RING])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .counters(P1, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &KUDO_KING_AMONG_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, dragon), (2, 2));
    assert_eq!(pt(&s, elves), (3, 3));
    for id in [dragon, elves] {
        assert!(s.characteristics(id).unwrap().has_subtype("Bear"));
    }
    assert!(s.characteristics(dragon).unwrap().has_subtype("Dragon"));
    assert_eq!(pt(&s, bf(&s, P0, &KUDO_KING_AMONG_BEARS)), (3, 3));
    let ring = bf(&s, P0, &SOL_RING);
    assert!(!s.characteristics(ring).unwrap().has_subtype("Bear"));
}

/// The Necrobloom: a Plant, or with seven differently named lands a Zombie
/// instead; repeated names count once.
#[test]
fn the_necrobloom_makes_plants_then_zombies() {
    let with = |lands: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[THE_NECROBLOOM])
            .battlefield(P0, lands)
            .hand(P0, &[FOREST])
            .build();
        let s = settle(&play_land(&s, P0, &FOREST));
        (
            count_of(&s, P0, &token_ids::PLANT_0_1_GREEN),
            count_of(&s, P0, &token_ids::ZOMBIE_2_2_BLACK),
        )
    };
    let six = [
        ISLAND,
        SWAMP,
        MOUNTAIN,
        PLAINS,
        DARKSTEEL_CITADEL,
        WASTELAND,
    ];
    assert_eq!(with(&six), (0, 1));
    assert_eq!(
        with(&[FOREST, ISLAND, ISLAND, SWAMP, SWAMP, MOUNTAIN]),
        (1, 0)
    );
}

/// The Necrobloom: land cards in your graveyard have dredge 2, other cards
/// don't.
#[test]
fn the_necrobloom_dredges_lands() {
    let at_draw = |yard: OracleId, library: usize| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Upkeep)
            .battlefield(P0, &[THE_NECROBLOOM])
            .graveyard(P0, &[yard])
            .library(P0, &vec![SOL_RING; library])
            .build();
        act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1))
    };
    let s = at_draw(FOREST, 3);
    let dredged = option(&s, P0, 1);
    assert!(dredged.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(dredged.player(P0).hand.len(), 1);
    assert_eq!(dredged.player(P0).library.len(), 1);
    assert_eq!(dredged.player(P0).graveyard.len(), 2);
    let drew = option(&s, P0, 0);
    assert!(drew.find_in_hand(P0, &SOL_RING).is_some());
    assert!(drew.find_in_graveyard(P0, &FOREST).is_some());
    // Neither a nonland card nor with one card in the library.
    assert!(at_draw(GRIZZLY_BEARS, 3).pending.is_none());
    assert!(at_draw(FOREST, 1).pending.is_none());
}

/// Obstinate Gargoyle: it flies while modified, as its persist counter
/// makes it.
#[test]
fn obstinate_gargoyle_persists_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSTINATE_GARGOYLE])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let gargoyle = bf(&s, P0, &OBSTINATE_GARGOYLE);
    assert!(!s.has_keyword(gargoyle, Keyword::Flying));
    let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(gargoyle)]));
    let back = bf(&s, P0, &OBSTINATE_GARGOYLE);
    assert_eq!(pt(&s, back), (1, 1));
    assert!(s.has_keyword(back, Keyword::Flying));
    let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(back)]));
    assert!(s.find_in_graveyard(P0, &OBSTINATE_GARGOYLE).is_some());
}

/// Ondu Knotmaster: another creature modified as it died; an opponent's
/// Aura doesn't modify it.
#[test]
fn ondu_knotmaster_grows_when_a_modified_creature_dies() {
    let after = |sc: Scenario| {
        let s = sc
            .battlefield(P0, &[ONDU_KNOTMASTER_THROW_A_LINE, GRIZZLY_BEARS])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        plus(&s, bf(&s, P0, &ONDU_KNOTMASTER_THROW_A_LINE))
    };
    assert_eq!(after(Scenario::new()), 0);
    let aura = |of| Scenario::new().attached(of, &PACIFISM, P0, &GRIZZLY_BEARS);
    assert_eq!(after(aura(P0)), 2);
    assert_eq!(after(aura(P1)), 0);
    let ring = |of| Scenario::new().attached(of, &BONESPLITTER, P0, &GRIZZLY_BEARS);
    assert_eq!(after(ring(P0)), 2);
    assert_eq!(after(ring(P1)), 2, "whoever controls the Equipment");
}

#[test]
fn throw_a_line_distributes_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[ONDU_KNOTMASTER_THROW_A_LINE])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_hand(P0, &ONDU_KNOTMASTER_THROW_A_LINE).unwrap();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let throw = |targets: Vec<Target>| {
        cast_adventure(&s, P0, card, targets, Payment::from_pool()).map(|s| resolve_top(&s))
    };
    assert!(throw(vec![bears]).is_err(), "both counters are distributed");
    let both = throw(vec![bears, bears]).unwrap();
    assert_eq!(plus(&both, bf(&both, P0, &GRIZZLY_BEARS)), 2);
    let each = throw(vec![bears, giant]).unwrap();
    assert_eq!(plus(&each, bf(&each, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(plus(&each, bf(&each, P0, &HILL_GIANT)), 1);
    let exiled = exiled(&each, &ONDU_KNOTMASTER_THROW_A_LINE);
    let s = resolve_top(&cast_from(&each, P0, exiled, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &ONDU_KNOTMASTER_THROW_A_LINE)), (2, 2));
}

/// Phlage: cast from hand it's sacrificed, the damage and life coming
/// anyway; escaped it stays, and attacks for three more.
#[test]
fn phlage_is_sacrificed_unless_it_escaped() {
    let s = Scenario::new()
        .hand(P0, &[PHLAGE_TITAN_OF_FIRES_FURY])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = play(&s, P0, &PHLAGE_TITAN_OF_FIRES_FURY, vec![]);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert!(
        s.find_in_graveyard(P0, &PHLAGE_TITAN_OF_FIRES_FURY)
            .is_some()
    );
}

#[test]
fn phlage_escapes_and_attacks() {
    let s = Scenario::new()
        .graveyard(P0, &[PHLAGE_TITAN_OF_FIRES_FURY])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s
        .find_in_graveyard(P0, &PHLAGE_TITAN_OF_FIRES_FURY)
        .unwrap();
    let others = |n: usize| {
        let yard = s.player(P0).graveyard.iter().filter(|id| **id != card);
        Payment {
            alternative: Some(AlternativeCost::Escape),
            additional: yard.take(n).map(|id| AdditionalCost::Exile(*id)).collect(),
            ..Payment::from_pool()
        }
    };
    assert!(cast_from(&s, P0, card, vec![], others(4)).is_err());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], others(5)).unwrap());
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let phlage = bf(&s, P0, &PHLAGE_TITAN_OF_FIRES_FURY);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    let s = settle(&choose_targets(
        &swing(&s, &[phlage]),
        P0,
        vec![Target::Player(P1)],
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (26, 14));
}

/// Planar Genesis: a land onto the battlefield tapped, or else any card into
/// hand; the rest go to the bottom.
#[test]
fn planar_genesis_puts_a_land_or_takes_a_card() {
    let s = Scenario::new()
        .hand(P0, &[PLANAR_GENESIS])
        .library(P0, &[SOL_RING, FOREST, ISLAND, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = play(&s, P0, &PLANAR_GENESIS, vec![]);
    let [ring, forest] = [SOL_RING, FOREST].map(|c| find_in_library(&s, P0, &c).unwrap());
    let top = |s: &GameState| {
        let first = s.player(P0).library[0];
        s.object(first).unwrap().card.oracle_id.clone()
    };
    let land = choose(&s, P0, vec![forest]);
    assert!(land.pending.is_none(), "{:?}", land.pending);
    let on = bf(&land, P0, &FOREST);
    assert!(land.object(on).unwrap().tapped);
    assert!(land.player(P0).hand.is_empty());
    assert_eq!(land.player(P0).library.len(), 4);
    assert_eq!(top(&land), Some(SWAMP));
    let declined = choose(&s, P0, vec![]);
    assert!(
        apply(
            &declined,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "a card is put into the hand"
    );
    let taken = choose(&declined, P0, vec![ring]);
    assert!(taken.find_in_hand(P0, &SOL_RING).is_some());
    assert!(taken.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(taken.player(P0).library.len(), 4);
    assert_eq!(top(&taken), Some(SWAMP));
}

#[test]
fn psychic_frog_grows_flies_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHIC_FROG])
        .hand(P0, &[ISLAND])
        .graveyard(P0, &[FOREST, FOREST])
        .unknown_library(P0, 2)
        .build();
    let frog = bf(&s, P0, &PSYCHIC_FROG);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let paying = |additional| Payment {
        additional,
        ..Payment::default()
    };
    let i = ability_index(&s, frog, "Discard a card");
    let s = settle(
        &activate(
            &s,
            P0,
            frog,
            i,
            vec![],
            paying(vec![AdditionalCost::Discard(island)]),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, frog), (2, 3));
    let exile = |n: usize| {
        let yard = s.player(P0).graveyard.iter().take(n);
        paying(yard.map(|id| AdditionalCost::Exile(*id)).collect())
    };
    let i = ability_index(&s, frog, "Exile three cards");
    assert!(activate(&s, P0, frog, i, vec![], exile(2)).is_err());
    let s = settle(&activate(&s, P0, frog, i, vec![], exile(3)).unwrap());
    assert!(s.has_keyword(frog, Keyword::Flying));
    let s = settle(&hit_unblocked(&s, frog));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Pyretic Rebirth: the card's mana value as damage to up to one target;
/// with the card gone from the graveyard, no damage (ruling).
#[test]
fn pyretic_rebirth_returns_a_card_and_burns() {
    let s = Scenario::new()
        .hand(P0, &[PYRETIC_REBIRTH])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .battlefield(P1, &[SHIVAN_DRAGON, TORMODS_CRYPT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = Target::Object(s.find_in_graveyard(P0, &HILL_GIANT).unwrap());
    let forest = Target::Object(s.find_in_graveyard(P0, &FOREST).unwrap());
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let cast = |targets| try_cast(&s, P0, &PYRETIC_REBIRTH, targets, Payment::from_pool());
    assert!(cast(vec![forest]).is_err(), "an artifact or creature card");
    let alone = resolve_top(&cast(vec![giant]).unwrap());
    assert!(alone.find_in_hand(P0, &HILL_GIANT).is_some());
    let both = cast(vec![giant, Target::Object(dragon)]).unwrap();
    let burnt = resolve_top(&both);
    assert!(burnt.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(burnt.object(dragon).unwrap().damage, 4);
    // The graveyard is exiled in response.
    let s = act(&both, GameAction::pass(P0));
    let crypt = bf(&s, P1, &TORMODS_CRYPT);
    let i = ability_index(&s, crypt, "graveyard");
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_none());
    assert_eq!(s.object(dragon).unwrap().damage, 0);
}

/// Riddle Gate Gargoyle: any attack of yours; the target is chosen after
/// paying.
#[test]
fn riddle_gate_gargoyle_gives_lifelink_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[RIDDLE_GATE_GARGOYLE, GRIZZLY_BEARS])
        .build();
    let s = with_energy(s, 2);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&swing(&s, &[bears]));
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    let paid = settle(&choose_targets(&paid, P0, vec![Target::Object(bears)]));
    assert!(paid.has_keyword(bears, Keyword::Lifelink));
    let declined = settle(&option(&s, P0, 1));
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    assert!(!declined.has_keyword(bears, Keyword::Lifelink));
}

/// Rosheen, Roaring Prophet: a milled card with {X}, or none.
#[test]
fn rosheen_roaring_prophet_mills_for_an_x() {
    let s = Scenario::new()
        .hand(P0, &[ROSHEEN_ROARING_PROPHET])
        .library(
            P0,
            &[
                FOREST,
                BLAZE,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                FIREBALL,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&play(&s, P0, &ROSHEEN_ROARING_PROPHET, vec![]));
    assert_eq!(s.player(P0).library.len(), 1);
    let blaze = s.find_in_graveyard(P0, &BLAZE).unwrap();
    let taken = choose(&s, P0, vec![blaze]);
    assert!(taken.find_in_hand(P0, &BLAZE).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.player(P0).hand.is_empty());
    assert_eq!(declined.player(P0).graveyard.len(), 6);
}

/// Rosheen, Roaring Prophet: {C}{C} for each card with {X} revealed, only
/// for costs with {X}.
#[test]
fn rosheen_roaring_prophet_makes_two_for_each_x_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSHEEN_ROARING_PROPHET])
        .hand(P0, &[BLAZE, FIREBALL, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rosheen = bf(&s, P0, &ROSHEEN_ROARING_PROPHET);
    let source = queries::mana_sources(&s, P0)
        .into_iter()
        .find(|m| m.object == rosheen)
        .unwrap();
    assert_eq!(source.choices.len(), 2);
    let naming = |objects: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::ManaAbilityChoice {
            source: rosheen,
            ability: source.ability,
            objects,
        }],
        ..Payment::default()
    };
    let tap = |cards| activate(&s, P0, rosheen, source.ability, vec![], naming(cards));
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    assert!(tap(vec![ring]).is_err());
    let one = tap(vec![s.find_in_hand(P0, &BLAZE).unwrap()]).unwrap();
    assert_eq!(one.player(P0).mana_pool.total(), 3);
    assert_eq!(tap(vec![]).unwrap().player(P0).mana_pool.total(), 1);
    let s = tap(source.choices.clone()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 5);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn rosheen_roaring_prophet_mana_is_only_for_x_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSHEEN_ROARING_PROPHET])
        .hand(P0, &[BLAZE, SOL_RING])
        .build();
    let rosheen = bf(&s, P0, &ROSHEEN_ROARING_PROPHET);
    let source = queries::mana_sources(&s, P0).remove(0);
    let payment = Payment {
        additional: vec![AdditionalCost::ManaAbilityChoice {
            source: rosheen,
            ability: source.ability,
            objects: source.choices.clone(),
        }],
        ..Payment::default()
    };
    let s = activate(&s, P0, rosheen, source.ability, vec![], payment).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
}

/// Scurry of Gremlins: the {E} counts the new tokens.
#[test]
fn scurry_of_gremlins_counts_creatures_after_making_them() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SCURRY_OF_GREMLINS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&play(&s, P0, &SCURRY_OF_GREMLINS, vec![]));
    assert_eq!(count_of(&s, P0, &token_ids::GREMLIN_1_1_RED), 2);
    assert_eq!(s.player(P0).energy(), 4);
    let s = use_ability(&s, P0, &SCURRY_OF_GREMLINS, "Pay {E}", vec![]).unwrap();
    assert_eq!(s.player(P0).energy(), 0);
    let s = settle(&s);
    let gremlin = bf(&s, P0, &token_ids::GREMLIN_1_1_RED);
    assert_eq!(pt(&s, gremlin), (2, 1));
    assert!(s.has_keyword(gremlin, Keyword::Haste));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// Sneaky Snacker returns on the third draw of the turn, not the second.
#[test]
fn sneaky_snacker_returns_on_the_third_draw() {
    let s = Scenario::new()
        .graveyard(P0, &[SNEAKY_SNACKER])
        .hand(P0, &[DIVINATION, DIVINATION])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert!(s.stack.is_empty());
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert_eq!(s.stack.len(), 1, "once, for the third");
    let s = settle(&s);
    let snacker = bf(&s, P0, &SNEAKY_SNACKER);
    assert!(s.object(snacker).unwrap().tapped);
}

#[test]
fn wight_of_the_reliquary_grows_and_fetches() {
    let s = Scenario::new()
        .battlefield(P0, &[WIGHT_OF_THE_RELIQUARY, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[SOL_RING, DARKSTEEL_CITADEL])
        .build();
    let wight = bf(&s, P0, &WIGHT_OF_THE_RELIQUARY);
    assert_eq!(pt(&s, wight), (3, 3));
    let i = ability_index(&s, wight, "Sacrifice another creature");
    assert!(activate(&s, P0, wight, i, vec![], sacrificing(wight)).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&activate(&s, P0, wight, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(pt(&s, wight), (4, 4));
    let citadel = find_in_library(&s, P0, &DARKSTEEL_CITADEL).unwrap();
    let s = choose(&s, P0, vec![citadel]);
    let citadel = bf(&s, P0, &DARKSTEEL_CITADEL);
    assert!(s.object(citadel).unwrap().tapped);
}

/// Bloodsoaked Insight: {1} less for each life lost; the exiled cards are
/// played by you, a land included, mana of any type casting the spells.
#[test]
fn bloodsoaked_insight_plays_the_opponents_cards() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_SPIKE, BLOODSOAKED_INSIGHT_SANGUINE_MORASS])
        .library(P1, &[SAVANNAH_LIONS, FOREST, SERRA_ANGEL, SOL_RING])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = play(&s, P0, &LAVA_SPIKE, vec![Target::Player(P1)]);
    let insight = &BLOODSOAKED_INSIGHT_SANGUINE_MORASS;
    let s = {
        let dear = Scenario::new()
            .hand(P0, &[BLOODSOAKED_INSIGHT_SANGUINE_MORASS])
            .mana(P0, ManaType::Red, 6)
            .build();
        let at = vec![Target::Player(P1)];
        assert!(try_cast(&dear, P0, insight, at.clone(), Payment::from_pool()).is_err());
        // {2}{B/R}{B/R}.
        play(&s, P0, insight, at)
    };
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let forest = exiled(&s, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, lions, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Bloodsoaked Insight: until the end of your next turn.
#[test]
fn bloodsoaked_insight_lasts_through_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[BLOODSOAKED_INSIGHT_SANGUINE_MORASS])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 7)
        .build();
    let insight = &BLOODSOAKED_INSIGHT_SANGUINE_MORASS;
    let s = play(&s, P0, insight, vec![Target::Player(P1)]);
    let main = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };
    let playable = |s: &GameState| {
        let land = GameAction::play_land(P0, exiled(s, &FOREST)).build();
        apply(s, land, &ApplyFlags::NONE).is_ok()
    };
    let s = main(&s, 3);
    assert!(playable(&s));
    assert!(!playable(&main(&s, 5)));
}

/// The modal double-faced cards' back faces: lands that enter tapped and
/// tap for either color.
#[test]
fn modal_back_faces_are_tapped_lands_of_two_colors() {
    use ManaType::*;
    for (card, name, colors) in [
        (
            BLOODSOAKED_INSIGHT_SANGUINE_MORASS,
            "Sanguine Morass",
            [Black, Red],
        ),
        (
            GLASSWING_GRACE_AGE_GRACED_CHAPEL,
            "Age-Graced Chapel",
            [White, Black],
        ),
        (
            LEGION_LEADERSHIP_LEGION_STRONGHOLD,
            "Legion Stronghold",
            [Red, White],
        ),
        (
            REVITALIZING_REPAST_OLD_GROWTH_GROVE,
            "Old-Growth Grove",
            [Black, Green],
        ),
        (
            RUSH_OF_INSPIRATION_CRACKLING_FALLS,
            "Crackling Falls",
            [Blue, Red],
        ),
        (
            STRENGTH_OF_THE_HARVEST_HAVEN_OF_THE_HARVEST,
            "Haven of the Harvest",
            [Green, White],
        ),
        (
            STUMP_STOMP_BURNWILLOW_CLEARING,
            "Burnwillow Clearing",
            [Red, Green],
        ),
        (
            SUPPRESSION_RAY_ORDERLY_PLAZA,
            "Orderly Plaza",
            [White, Blue],
        ),
        (
            WATERLOGGED_TEACHINGS_INUNDATED_ARCHIVE,
            "Inundated Archive",
            [Blue, Black],
        ),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_in_hand(P0, &card).unwrap();
        let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
        let land = s.permanents_controlled_by(P0)[0];
        assert_eq!(face_name(&s, land), name);
        assert!(s.object(land).unwrap().tapped, "{name}");
        let s = Scenario::new()
            .battlefield_transformed(P0, std::slice::from_ref(&card))
            .build();
        let land = s.permanents_controlled_by(P0)[0];
        let choices = &queries::mana_sources(&s, P0)[0];
        for color in ManaType::ALL {
            let tapped =
                activate_for_mana(&s, P0, land, choices.ability, Payment::default(), color);
            assert_eq!(tapped.is_ok(), colors.contains(&color), "{name}: {color:?}");
        }
    }
}

#[test]
fn glasswing_grace_and_strength_of_the_harvest_enchant() {
    let enchanted = |aura: &OracleId, more: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P0, more)
            .battlefield(P1, &[HILL_GIANT, GLORIOUS_ANTHEM])
            .attached(P0, aura, P0, &GRIZZLY_BEARS)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        (s, bears)
    };
    let (s, bears) = enchanted(&GLASSWING_GRACE_AGE_GRACED_CHAPEL, &[]);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    // The Bears, the Aura, and an enchantment creature counted once.
    let (s, bears) = enchanted(
        &STRENGTH_OF_THE_HARVEST_HAVEN_OF_THE_HARVEST,
        &[COURSER_OF_KRUPHIX, SOL_RING],
    );
    assert_eq!(pt(&s, bears), (5, 5));
}

#[test]
fn legion_leadership_and_revitalizing_repast_boost_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                LEGION_LEADERSHIP_LEGION_STRONGHOLD,
                REVITALIZING_REPAST_OLD_GROWTH_GROVE,
            ],
        )
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let at = || vec![Target::Object(bears)];
    let s = play(&s, P0, &REVITALIZING_REPAST_OLD_GROWTH_GROVE, at());
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = play(&s, P0, &LEGION_LEADERSHIP_LEGION_STRONGHOLD, at());
    assert_eq!(pt(&s, bears), (6, 3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Rush of Inspiration: discard at random unless you pay {E}{E}.
#[test]
fn rush_of_inspiration_discards_unless_two_energy_is_paid() {
    let after = |energy| {
        let s = Scenario::new()
            .hand(P0, &[RUSH_OF_INSPIRATION_CRACKLING_FALLS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 3)
            .build();
        play(
            &with_energy(s, energy),
            P0,
            &RUSH_OF_INSPIRATION_CRACKLING_FALLS,
            vec![],
        )
    };
    let s = after(2);
    let paid = option(&s, P0, 0);
    assert_eq!(
        (paid.player(P0).hand.len(), paid.player(P0).energy()),
        (2, 0)
    );
    let declined = option(&s, P0, 1);
    assert_eq!(
        (declined.player(P0).hand.len(), declined.player(P0).energy()),
        (1, 2)
    );
    let short = after(1);
    assert!(short.pending.is_none());
    assert_eq!(short.player(P0).hand.len(), 1);
}

#[test]
fn stump_stomp_bites() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[STUMP_STOMP_BURNWILLOW_CLEARING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let targets = [giant, angel].map(Target::Object).to_vec();
    let s = play(&s, P0, &STUMP_STOMP_BURNWILLOW_CLEARING, targets);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Suppression Ray: only creatures it tapped may be chosen (ruling), up to
/// the {E} paid.
#[test]
fn suppression_ray_stuns_what_it_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, WIND_DRAKE])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[SUPPRESSION_RAY_ORDERLY_PLAZA])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = play(
        &with_energy(s, 2),
        P0,
        &SUPPRESSION_RAY_ORDERLY_PLAZA,
        vec![Target::Player(P1)],
    );
    let [bears, giant, drake, angel] =
        [GRIZZLY_BEARS, HILL_GIANT, WIND_DRAKE, SERRA_ANGEL].map(|c| bf(&s, P1, &c));
    assert!(s.object(bears).unwrap().tapped && s.object(drake).unwrap().tapped);
    assert!(!s.object(bf(&s, P0, &LLANOWAR_ELVES)).unwrap().tapped);
    let paying = |n: u32| {
        (0..3)
            .map(|i| option(&s, P0, i))
            .find(|after| after.player(P0).energy() == 2 - n)
            .unwrap()
    };
    let none = paying(0);
    assert!(none.pending.is_none() && none.stack.is_empty());
    let two = paying(2);
    let choosing = |ids: Vec<ObjectId>| {
        apply(
            &two,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choosing(vec![angel]).is_err(), "it was already tapped");
    assert!(choosing(vec![bears, giant, drake]).is_err());
    let after = choosing(vec![bears, drake]).unwrap();
    let counters = [bears, giant, drake, angel].map(|id| stunned(&after, id));
    assert_eq!(counters, [1, 0, 1, 0]);
    let one = choosing(vec![giant]).unwrap();
    assert_eq!(stunned(&one, giant), 1, "up to that many");
}

#[test]
fn waterlogged_teachings_finds_an_instant_or_a_card_with_flash() {
    let s = Scenario::new()
        .hand(P0, &[WATERLOGGED_TEACHINGS_INUNDATED_ARCHIVE])
        .library(P0, &[LAVA_SPIKE, LIGHTNING_BOLT, RESTORATION_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = play(&s, P0, &WATERLOGGED_TEACHINGS_INUNDATED_ARCHIVE, vec![]);
    let of = |c: &OracleId| vec![find_in_library(&s, P0, c).unwrap()];
    let find = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(find(of(&LAVA_SPIKE)).is_err());
    assert!(find(of(&LIGHTNING_BOLT)).is_ok());
    let s = find(of(&RESTORATION_ANGEL)).unwrap();
    assert!(s.find_in_hand(P0, &RESTORATION_ANGEL).is_some());
}

/// Breya: two Thopters, and each mode for two artifacts, Breya one of them
/// (ruling).
#[test]
fn breya_makes_thopters_and_sacrifices_two_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[BREYA_ETHERIUM_SHAPER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&play(&s, P0, &BREYA_ETHERIUM_SHAPER, vec![]));
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert_eq!(count_of(&s, P0, &token_ids::THOPTER_1_1_BLUE), 2);
    let breya = bf(&s, P0, &BREYA_ETHERIUM_SHAPER);
    let thopter = bf(&s, P0, &token_ids::THOPTER_1_1_BLUE);
    assert!(s.has_keyword(thopter, Keyword::Flying));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, breya, "Sacrifice two artifacts");
    let using = |mode: usize, targets: Vec<Target>, paid: &[ObjectId]| {
        let paid = paid.iter().map(|id| AdditionalCost::Sacrifice(*id));
        apply(
            &s,
            GameAction::activate(P0, breya, i)
                .mode(mode)
                .targets(targets)
                .payment(Payment {
                    additional: paid.collect(),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .map(|s| settle(&s))
    };
    let both = [breya, thopter];
    assert!(using(2, vec![], &[thopter]).is_err());
    let hit = using(0, vec![Target::Player(P1)], &both).unwrap();
    assert_eq!(hit.player(P1).life, 17);
    let shrunk = using(1, vec![Target::Object(angel)], &both).unwrap();
    assert!(shrunk.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let gained = using(2, vec![], &both).unwrap();
    assert_eq!(gained.player(P0).life, 25);
    assert!(
        gained
            .find_in_graveyard(P0, &BREYA_ETHERIUM_SHAPER)
            .is_some()
    );
}

/// Kaalia: an Angel, Demon or Dragon enters tapped and attacking; not when
/// it attacks a planeswalker (ruling).
#[test]
fn kaalia_brings_an_angel_into_the_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[KAALIA_OF_THE_VAST])
        .battlefield(P1, &[GIDEON_JURA])
        .hand(P0, &[SERRA_ANGEL, SHIVAN_DRAGON, HILL_GIANT])
        .build();
    let kaalia = bf(&s, P0, &KAALIA_OF_THE_VAST);
    let gideon = bf(&s, P1, &GIDEON_JURA);
    let at = to_declare_attackers(&s);
    let s = settle(&attack(&at, P0, &[kaalia], P1));
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let declined = settle(&choose(&s, P0, vec![]));
    assert_eq!(declined.player(P0).hand.len(), 3);
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let s = settle(&choose(&s, P0, vec![dragon]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    assert!(s.object(dragon).unwrap().tapped);
    let attacking = ObjectFilter::creature().attacking_player(ControllerFilter::Opponent);
    assert!(s.objects_matching(&attacking, P0, None).contains(&dragon));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 13);
    // Attacking a planeswalker.
    let s = act(
        &at,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: kaalia,
                target: AttackTarget::Planeswalker(gideon),
            }],
        )
        .build(),
    );
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Cursed Wombat: a permanent entering with +1/+1 counters triggers the
/// ability it's granted (ruling).
#[test]
fn cursed_wombat_sees_a_creature_enter_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_WOMBAT])
        .hand(P0, &[FAITHFUL_WATCHDOG])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&play(&s, P0, &FAITHFUL_WATCHDOG, vec![]));
    assert_eq!(plus(&s, bf(&s, P0, &FAITHFUL_WATCHDOG)), 4);
}

/// Cursed Wombat: the ability a returned Wombat grants is another one, which
/// may trigger again that turn (ruling).
#[test]
fn a_returned_cursed_wombat_grants_a_new_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[CURSED_WOMBAT, GRIZZLY_BEARS])
        .hand(P0, &[BATTLEGROWTH, BATTLEGROWTH, BOOMERANG])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let grow = |s: &GameState| settle(&play(s, P0, &BATTLEGROWTH, vec![Target::Object(bears)]));
    let s = grow(&s);
    assert_eq!(plus(&s, bears), 2);
    let wombat = Target::Object(bf(&s, P0, &CURSED_WOMBAT));
    let s = play(&s, P0, &BOOMERANG, vec![wombat]);
    let s = grow(&play(&s, P0, &CURSED_WOMBAT, vec![]));
    assert_eq!(plus(&s, bears), 4);
}

/// Arna Kennerüd doubles the counters, then copies the nontoken Auras and
/// Equipment attached to the attacker, onto it.
#[test]
fn arna_kennerud_doubles_counters_and_copies_attachments() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNA_KENNERUD_SKYCAPTAIN, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    // The Giant isn't modified: one trigger.
    let s = swing(&s, &[bears, giant]);
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    assert_eq!(plus(&s, bears), 2);
    assert_eq!(count_of(&s, P0, &BONESPLITTER), 2);
    assert_eq!(count_of(&s, P0, &HOLY_STRENGTH), 2);
    // 2/2, two counters, two Bonesplitters, two Holy Strengths.
    assert_eq!(pt(&s, bears), (2 + 2 + 4 + 2, 2 + 2 + 4));
}

/// Arna Kennerüd: ward—discard a card.
#[test]
fn arna_kennerud_has_ward_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARNA_KENNERUD_SKYCAPTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let arna = bf(&s, P0, &ARNA_KENNERUD_SKYCAPTAIN);
    // No card left to discard: countered.
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(arna)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.object(arna).unwrap().damage, 0);
}

/// Izzet Generatorium: one more {E}; two of them, two more. The draw needs
/// four {E} paid or lost this turn.
#[test]
fn izzet_generatorium_adds_energy_and_draws_after_four_spent() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                IZZET_GENERATORIUM,
                IZZET_GENERATORIUM,
                LONGTUSK_CUB,
                LONGTUSK_CUB,
            ],
        )
        .hand(P0, &[EMISSARY_OF_SOULFIRE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&play(&s, P0, &EMISSARY_OF_SOULFIRE, vec![]));
    assert_eq!(s.player(P0).energy(), 5);
    let draw = |s: &GameState| use_ability(s, P0, &IZZET_GENERATORIUM, "Draw a card", vec![]);
    let pump =
        |s: &GameState| resolve_top(&use_ability(s, P0, &LONGTUSK_CUB, "+1/+1", vec![]).unwrap());
    let s = pump(&s);
    assert!(draw(&s).is_err(), "two paid");
    let s = pump(&s);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&draw(&s).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Emissary of Soulfire: each exalted counter is an instance of exalted.
#[test]
fn emissary_of_soulfire_puts_exalted_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[EMISSARY_OF_SOULFIRE, GRIZZLY_BEARS])
        .build();
    let s = with_energy(s, 4);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let put = |s: &GameState| {
        resolve_top(
            &use_ability(
                s,
                P0,
                &EMISSARY_OF_SOULFIRE,
                "exalted counter",
                vec![Target::Object(bears)],
            )
            .unwrap(),
        )
    };
    let s = put(&put(&s));
    assert_eq!(s.player(P0).energy(), 0);
    let s = swing(&s, &[bears]);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(pt(&settle(&s), bears), (4, 4));
}

/// Nadu, Winged Wisdom: the first two times each creature becomes a target
/// each turn, the top card goes onto the battlefield or into the hand; a
/// Nadu that has come back grants another ability (its ruling).
#[test]
fn nadu_reveals_twice_each_turn_for_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NADU_WINGED_WISDOM, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH; 4])
        .hand(P0, &[BOOMERANG])
        .library(
            P0,
            &[SOL_RING, FOREST, SOL_RING, SOL_RING, SOL_RING, SOL_RING],
        )
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let nadu = bf(&s, P0, &NADU_WINGED_WISDOM);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let grow =
        |s: &GameState, on: ObjectId| settle(&play(s, P0, &GIANT_GROWTH, vec![Target::Object(on)]));
    let s = grow(&s, bears);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let s = grow(&s, bears);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let third = grow(&s, bears);
    assert_eq!(third.player(P0).library.len(), 4, "only twice");
    assert_eq!(grow(&third, nadu).player(P0).library.len(), 3, "its own");
    // Boomerang targets Nadu, which reveals; a new Nadu's ability is new.
    let s = settle(&play(&s, P0, &BOOMERANG, vec![Target::Object(nadu)]));
    let s = settle(&play(&s, P0, &NADU_WINGED_WISDOM, vec![]));
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(grow(&s, bears).player(P0).library.len(), 2);
}
