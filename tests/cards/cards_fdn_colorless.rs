//! Behaviour tests for the colorless Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Index (into `abilities_of`) of the source's `n`th activated ability.
fn activated_index(s: &GameState, source: ObjectId, n: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .nth(n)
        .map(|(i, _)| i)
        .expect("no such activated ability")
}

fn equip_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .expect("no equip ability")
}

/// Answers a pending "you may" with yes (1) or no (0).
fn may(s: &GameState, yes: bool) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ),
        "expected a \"you may\" choice, got {:?}",
        s.pending
    );
    option(s, P0, yes as usize)
}

/// Declares `attackers` at P1, no blocks, and runs to combat damage.
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = resolve_top(&attack(s, P0, attackers, P1));
    let s = resolve_top(&act_blocks(&s, vec![]));
    assert_eq!(s.turn.step, Step::CombatDamage);
    s
}

fn act_blocks(s: &GameState, blockers: Vec<BlockDeclaration>) -> GameState {
    apply(
        s,
        GameAction::declare_blockers(P1, blockers).build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn basilisk_collar_grants_deathtouch_and_lifelink() {
    // "Equipped creature has deathtouch and lifelink. Equip {2}"
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BASILISK_COLLAR, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let s = resolve_top(&block(&s, P1, angel, bear));
    assert!(
        s.object(angel).is_none(),
        "2 deathtouch damage kills the 4/4"
    );
    assert_eq!(s.player(P0).life, 22, "lifelink");
}

#[test]
fn basilisk_collar_equips_for_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[BEAR_CUB, BASILISK_COLLAR])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let collar = s.find_on_battlefield(P0, &BASILISK_COLLAR).unwrap();
    let i = equip_index(&s, collar);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            collar,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(collar).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn burnished_hart_fetches_two_basic_lands_tapped() {
    // "{3}, Sacrifice this creature: Search your library for up to two basic
    // land cards, put them onto the battlefield tapped, then shuffle."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[BURNISHED_HART])
        .library(P0, &[BEAR_CUB, FOREST, PLAINS])
        .build();
    let hart = s.find_on_battlefield(P0, &BURNISHED_HART).unwrap();
    assert_eq!((s.power(hart), s.toughness(hart)), (Some(2), Some(2)));
    let lands = s.player(P0).library[1..].to_vec();
    let s = activate(&s, P0, hart, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(hart).is_none(), "sacrificed as a cost");
    let s = choose(&resolve_top(&s), P0, lands);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(plains).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn campus_guide_puts_a_basic_land_on_top() {
    // "When this creature enters, you may search your library for a basic
    // land card, reveal it, then shuffle and put that card on top."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .hand(P0, &[CAMPUS_GUIDE])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &CAMPUS_GUIDE, vec![], Payment::from_pool()));
    let guide = s.find_on_battlefield(P0, &CAMPUS_GUIDE).unwrap();
    assert_eq!((s.power(guide), s.toughness(guide)), (Some(2), Some(1)));
    let s = may(&resolve_top(&s), true);
    let forest = s.player(P0).library[2];
    let s = choose(&s, P0, vec![forest]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(FOREST));
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn feldons_cane_shuffles_the_graveyard_into_the_library() {
    // "{T}, Exile this artifact: Shuffle your graveyard into your library."
    let s = Scenario::new()
        .battlefield(P0, &[FELDONS_CANE])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .graveyard(P1, &[FOREST])
        .library(P0, &[PLAINS])
        .build();
    let cane = s.find_on_battlefield(P0, &FELDONS_CANE).unwrap();
    let s = activate(&s, P0, cane, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(cane).is_none());
    assert_eq!(s.exile.len(), 1, "exiled as a cost");
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 1, "only your graveyard");
}

#[test]
fn gate_colossus_has_affinity_for_gates() {
    // "Affinity for Gates." Two Gates make it cost {6}.
    let base = Scenario::new()
        .battlefield(P0, &[AZORIUS_GUILDGATE, BOROS_GUILDGATE])
        .hand(P0, &[GATE_COLOSSUS]);
    let short = base.clone().mana(P0, ManaType::Colorless, 5).build();
    assert!(try_cast(&short, P0, &GATE_COLOSSUS, vec![], Payment::from_pool()).is_err());
    let s = base.mana(P0, ManaType::Colorless, 6).build();
    let s = resolve_top(&cast(&s, P0, &GATE_COLOSSUS, vec![], Payment::from_pool()));
    let colossus = s.find_on_battlefield(P0, &GATE_COLOSSUS).unwrap();
    assert_eq!(
        (s.power(colossus), s.toughness(colossus)),
        (Some(8), Some(8))
    );
}

#[test]
fn gate_colossus_cant_be_blocked_by_power_two_or_less() {
    // "This creature can't be blocked by creatures with power 2 or less."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GATE_COLOSSUS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let colossus = s.find_on_battlefield(P0, &GATE_COLOSSUS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack(&s, P0, &[colossus], P1));
    let bad = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bear,
            attacker: colossus,
        }],
    )
    .build();
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = block(&s, P1, angel, colossus);
    assert_eq!(s.turn.step, Step::DeclareBlockers);
}

#[test]
fn gate_colossus_returns_to_the_library_top_when_a_gate_enters() {
    // "Whenever a Gate you control enters, you may put this card from your
    // graveyard on top of your library."
    let s = Scenario::new()
        .graveyard(P0, &[GATE_COLOSSUS])
        .hand(P0, &[AZORIUS_GUILDGATE])
        .library(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &AZORIUS_GUILDGATE);
    assert_eq!(s.stack.len(), 1, "the graveyard trigger");
    let s = resolve_top(&s);
    let declined = may(&s, false);
    assert!(declined.find_in_graveyard(P0, &GATE_COLOSSUS).is_some());
    let s = may(&s, true);
    assert!(s.player(P0).graveyard.is_empty());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(GATE_COLOSSUS));
}

#[test]
fn gleaming_barrier_is_a_defender_that_leaves_a_treasure() {
    // "Defender. When this creature dies, create a Treasure token."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLEAMING_BARRIER])
        .build();
    let wall = s.find_on_battlefield(P0, &GLEAMING_BARRIER).unwrap();
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(0), Some(4)));
    let attack_with_wall = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: wall,
            target: AttackTarget::Player(P1),
        }],
    )
    .build();
    assert!(apply(&s, attack_with_wall, &ApplyFlags::NONE).is_err());

    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[GLEAMING_BARRIER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let wall = s.find_on_battlefield(P0, &GLEAMING_BARRIER).unwrap();
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(wall)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&bolt(&s));
    assert!(s.object(wall).is_none());
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

#[test]
fn goblin_firebomb_has_flash_and_destroys_a_permanent() {
    // "Flash. {7}, {T}, Sacrifice this artifact: Destroy target permanent."
    let s = Scenario::new()
        .step(Step::Upkeep)
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[GOBLIN_FIREBOMB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_FIREBOMB,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GOBLIN_FIREBOMB).is_some());

    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 7)
        .battlefield(P0, &[GOBLIN_FIREBOMB])
        .battlefield(P1, &[FOREST])
        .build();
    let bomb = s.find_on_battlefield(P0, &GOBLIN_FIREBOMB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = activated_index(&s, bomb, 0);
    let s = activate(
        &s,
        P0,
        bomb,
        i,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(bomb).is_none(), "sacrificed");
    let s = resolve_top(&s);
    assert!(s.object(forest).is_none());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

#[test]
fn goldvein_pick_pumps_and_makes_treasure_on_combat_damage() {
    // "Equipped creature gets +1/+1. Whenever equipped creature deals combat
    // damage to a player, create a Treasure token."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GOLDVEIN_PICK, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    let s = attack_unblocked(&s, &[bear]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

#[test]
fn hedron_archive_taps_for_two_colorless_and_draws_two() {
    // "{T}: Add {C}{C}. {2}, {T}, Sacrifice this artifact: Draw two cards."
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_ARCHIVE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let archive = s.find_on_battlefield(P0, &HEDRON_ARCHIVE).unwrap();
    let tapped = activate(&s, P0, archive, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert!(tapped.stack.is_empty(), "a mana ability");

    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[HEDRON_ARCHIVE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let archive = s.find_on_battlefield(P0, &HEDRON_ARCHIVE).unwrap();
    let i = activated_index(&s, archive, 1);
    let s = resolve_top(&activate(&s, P0, archive, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(archive).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn mazemind_tome_scries_draws_and_exiles_at_four_pages() {
    // "{T}, Put a page counter on this artifact: Scry 1. {2}, {T}, Put a page
    // counter on this artifact: Draw a card. When there are four or more
    // page counters on this artifact, exile it. If you do, you gain 4 life."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[MAZEMIND_TOME])
        .library(P0, &[FOREST, PLAINS])
        .build();
    let tome = s.find_on_battlefield(P0, &MAZEMIND_TOME).unwrap();
    let draw = activated_index(&s, tome, 1);
    let s = resolve_top(&activate(&s, P0, tome, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.object(tome)
            .unwrap()
            .counter(&CounterKind::Named("page".into())),
        1
    );

    // With three page counters, the fourth (from the scry ability) exiles it.
    let s = Scenario::new()
        .battlefield(P0, &[MAZEMIND_TOME])
        .counters(P0, &MAZEMIND_TOME, CounterKind::Named("page".into()), 3)
        .library(P0, &[FOREST, PLAINS])
        .build();
    let tome = s.find_on_battlefield(P0, &MAZEMIND_TOME).unwrap();
    let scry = activated_index(&s, tome, 0);
    let s = activate(&s, P0, tome, scry, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the scry ability and the page trigger");
    let s = resolve_top(&s);
    assert!(s.object(tome).is_none(), "exiled");
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).life, 24);
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 1),
        other => panic!("expected scry 1, got {other:?}"),
    }
}

#[test]
fn meteor_golem_destroys_a_nonland_permanent_an_opponent_controls() {
    // "When this creature enters, destroy target nonland permanent an
    // opponent controls."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 7)
        .hand(P0, &[METEOR_GOLEM])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FOREST, SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &METEOR_GOLEM, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [forest, mine] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bad)],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).is_none());
    let golem = s.find_on_battlefield(P0, &METEOR_GOLEM).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(3), Some(3)));
}

#[test]
fn pirates_cutlass_attaches_to_a_pirate_as_it_enters() {
    // "When this Equipment enters, attach it to target Pirate you control.
    // Equipped creature gets +2/+1."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[PIRATES_CUTLASS])
        .battlefield(P0, &[BRINEBORN_CUTTHROAT, BEAR_CUB])
        .build();
    let pirate = s.find_on_battlefield(P0, &BRINEBORN_CUTTHROAT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIRATES_CUTLASS,
        vec![],
        Payment::from_pool(),
    ));
    let not_a_pirate = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bear)],
    };
    assert!(apply(&s, not_a_pirate, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pirate)]));
    let cutlass = s.find_on_battlefield(P0, &PIRATES_CUTLASS).unwrap();
    assert_eq!(s.object(cutlass).unwrap().attached_to, Some(pirate));
    assert_eq!((s.power(pirate), s.toughness(pirate)), (Some(4), Some(2)));
}

#[test]
fn quick_draw_katana_only_works_during_your_turn() {
    // "During your turn, equipped creature gets +2/+0 and has first strike."
    let mine = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &QUICK_DRAW_KATANA, P0, &BEAR_CUB)
        .build();
    let bear = mine.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((mine.power(bear), mine.toughness(bear)), (Some(4), Some(2)));
    assert!(mine.has_keyword(bear, Keyword::FirstStrike));

    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &QUICK_DRAW_KATANA, P0, &BEAR_CUB)
        .build();
    let bear = theirs.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(theirs.power(bear), Some(2));
    assert!(!theirs.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn ramos_grows_per_color_and_makes_ten_mana_once_a_turn() {
    // "Flying. Whenever you cast a spell, put a +1/+1 counter on Ramos for
    // each of that spell's colors."
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[RAMOS_DRAGON_ENGINE])
        .hand(P0, &[BALMOR_BATTLEMAGE_CAPTAIN])
        .build();
    let ramos = s.find_on_battlefield(P0, &RAMOS_DRAGON_ENGINE).unwrap();
    assert!(s.has_keyword(ramos, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &BALMOR_BATTLEMAGE_CAPTAIN,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the spell and Ramos's trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(ramos)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2,
        "a blue-red spell"
    );
    assert_eq!(s.power(ramos), Some(6));

    // "Remove five +1/+1 counters from Ramos: Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}.
    // Activate only once each turn."
    let s = Scenario::new()
        .battlefield(P0, &[RAMOS_DRAGON_ENGINE])
        .counters(P0, &RAMOS_DRAGON_ENGINE, CounterKind::PlusOnePlusOne, 10)
        .build();
    let ramos = s.find_on_battlefield(P0, &RAMOS_DRAGON_ENGINE).unwrap();
    let i = activated_index(&s, ramos, 0);
    let s = activate(&s, P0, ramos, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.stack.is_empty(), "a mana ability");
    let pool = &s.player(P0).mana_pool;
    for m in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(pool.get(m), 2, "{m:?}");
    }
    assert_eq!(
        s.object(ramos)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        5
    );
    assert!(
        activate(&s, P0, ramos, i, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
}

#[test]
fn ravenous_amulet_draws_and_drains_by_soul_counters() {
    // "{1}, {T}, Sacrifice a creature: Draw a card and put a soul counter on
    // this artifact. Activate only as a sorcery."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[RAVENOUS_AMULET, BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let amulet = s.find_on_battlefield(P0, &RAVENOUS_AMULET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, amulet, 0, vec![], pay).unwrap());
    assert!(s.object(bear).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.object(amulet)
            .unwrap()
            .counter(&CounterKind::Named("soul".into())),
        1
    );

    // "{4}, {T}, Sacrifice this artifact: Each opponent loses life equal to
    // the number of soul counters on this artifact."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[RAVENOUS_AMULET])
        .counters(P0, &RAVENOUS_AMULET, CounterKind::Named("soul".into()), 3)
        .build();
    let amulet = s.find_on_battlefield(P0, &RAVENOUS_AMULET).unwrap();
    let s = resolve_top(&activate(&s, P0, amulet, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(amulet).is_none());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn ravenous_amulet_first_ability_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[RAVENOUS_AMULET, BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let amulet = s.find_on_battlefield(P0, &RAVENOUS_AMULET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, amulet, 0, vec![], pay).is_err());
}

#[test]
fn scrawling_crawler_makes_everyone_draw_and_punishes_opponents() {
    // "At the beginning of your upkeep, each player draws a card. Whenever
    // an opponent draws a card, that player loses 1 life."
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SCRAWLING_CRAWLER])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let crawler = s.find_on_battlefield(P0, &SCRAWLING_CRAWLER).unwrap();
    assert_eq!((s.power(crawler), s.toughness(crawler)), (Some(3), Some(2)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.stack.len(), 1, "only the opponent's draw triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn solemn_simulacrum_ramps_on_entry_and_draws_on_death() {
    // "When this creature enters, you may search your library for a basic
    // land card, put that card onto the battlefield tapped, then shuffle.
    // When this creature dies, you may draw a card."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[SOLEMN_SIMULACRUM, LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB, FOREST, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLEMN_SIMULACRUM,
        vec![],
        Payment::from_pool(),
    ));
    let s = may(&resolve_top(&s), true);
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);

    let golem = s.find_on_battlefield(P0, &SOLEMN_SIMULACRUM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    ));
    assert!(s.object(golem).is_none());
    let s = resolve_top(&s);
    let declined = may(&s, false);
    assert!(declined.player(P0).hand.is_empty());
    let s = may(&s, true);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn soul_guide_lantern_exiles_graveyards_or_draws() {
    // "When this artifact enters, exile target card from a graveyard."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .hand(P0, &[SOUL_GUIDE_LANTERN])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_GUIDE_LANTERN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    exiled(&s, &BEAR_CUB);

    // "{T}, Sacrifice this artifact: Exile each opponent's graveyard."
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_GUIDE_LANTERN])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .build();
    let lantern = s.find_on_battlefield(P0, &SOUL_GUIDE_LANTERN).unwrap();
    let i = activated_index(&s, lantern, 0);
    let s = resolve_top(&activate(&s, P0, lantern, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "yours is left (the Angel and the sacrificed Lantern)"
    );

    // "{1}, {T}, Sacrifice this artifact: Draw a card."
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[SOUL_GUIDE_LANTERN])
        .library(P0, &[FOREST])
        .build();
    let lantern = s.find_on_battlefield(P0, &SOUL_GUIDE_LANTERN).unwrap();
    let i = activated_index(&s, lantern, 1);
    let s = resolve_top(&activate(&s, P0, lantern, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(lantern).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rule 400.7: "exile it. If you do, you gain 4 life": a Mazemind Tome
/// destroyed with its trigger on the stack is a new object in the
/// graveyard; it isn't exiled, and no life is gained.
#[test]
fn mazemind_tome_gains_nothing_if_it_left_in_response() {
    let smash = CardDefinition::instant(OracleId::new("test-smash"), "Test Smash", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[MAZEMIND_TOME])
        .counters(P0, &MAZEMIND_TOME, CounterKind::Named("page".into()), 3)
        .card_in_hand(P0, smash)
        .library(P0, &[FOREST, PLAINS])
        .build();
    let tome = s.find_on_battlefield(P0, &MAZEMIND_TOME).unwrap();
    let scry = activated_index(&s, tome, 0);
    let s = activate(&s, P0, tome, scry, vec![], Payment::from_pool()).unwrap();
    let smash = s.find_in_hand_named(P0, "Test Smash").unwrap();
    let s = cast_from(
        &s,
        P0,
        smash,
        vec![Target::Object(tome)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &MAZEMIND_TOME).is_some());
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Pirate's Cutlass: "target Pirate you control" can be a noncreature
/// Pirate permanent (it just stays unattached, rule 301.5c).
#[test]
fn pirates_cutlass_can_target_a_noncreature_pirate() {
    let s = Scenario::new()
        .hand(P0, &[PIRATES_CUTLASS])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIRATES_CUTLASS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(core)]));
    let cutlass = s.find_on_battlefield(P0, &PIRATES_CUTLASS).unwrap();
    assert_eq!(s.object(cutlass).unwrap().attached_to, None);
}

/// Mazemind Tome: rule 603.8: it triggers on its state, which isn't an
/// intervening "if": it's exiled though it has lost its counters since.
#[test]
fn mazemind_tome_is_exiled_even_if_it_loses_its_pages() {
    let page = CounterKind::Named("page".into());
    let s = Scenario::new()
        .battlefield(P0, &[MAZEMIND_TOME])
        .battlefield(P1, &[VAMPIRE_HEXMAGE])
        .counters(P0, &MAZEMIND_TOME, page, 3)
        .library(P0, &[FOREST, PLAINS])
        .build();
    let tome = s.find_on_battlefield(P0, &MAZEMIND_TOME).unwrap();
    let hexmage = s.find_on_battlefield(P1, &VAMPIRE_HEXMAGE).unwrap();
    let scry = activated_index(&s, tome, 0);
    let s = activate(&s, P0, tome, scry, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let sacrifice = ability_index(&s, hexmage, "Sacrifice");
    let counters_off = vec![Target::Object(tome)];
    let s = activate(&s, P1, hexmage, sacrifice, counters_off, Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.object(tome).unwrap().counters.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(tome).is_none());
    assert_eq!(s.player(P0).life, 24);
}
