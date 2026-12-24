//! Behaviour tests for the green Final Fantasy Commander (FIC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// How many +1/+1 counters are on it.
fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Whether P0 may choose these targets for the trigger waiting for them.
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

/// Where its mana ability is among its abilities.
fn mana_ability(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// Whether P0 may not choose these objects now.
fn refused_choice(s: &GameState, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Bugenhagen: "Reach. At the beginning of your upkeep, if you control a
/// creature with power 7 or greater, draw a card. {T}: Add one mana of any
/// color."
#[test]
fn bugenhagen_draws_with_a_seven_power_creature() {
    let with = |card: OracleId, active: PlayerId| {
        let s = Scenario::new()
            .battlefield(P0, &[BUGENHAGEN_WISE_ELDER, card])
            .battlefield(P1, &[GIGANTOSAURUS])
            .unknown_library(P0, 3);
        at_upkeep_of(s, active)
    };
    let s = with(GIGANTOSAURUS, P0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
    // Checked again as it resolves.
    let mut gone = s.clone();
    let saurus = bf(&gone, P0, &GIGANTOSAURUS);
    gone.object_mut(saurus)
        .unwrap()
        .counters
        .insert(CounterKind::MinusOneMinusOne, 4);
    assert_eq!(resolve_top(&gone).player(P0).hand.len(), 0);
    assert!(with(COLOSSAL_DREADMAW, P0).stack.is_empty(), "power 6");
    assert!(with(GIGANTOSAURUS, P1).stack.is_empty(), "not your upkeep");

    let elder = bf(&s, P0, &BUGENHAGEN_WISE_ELDER);
    assert!(s.has_keyword(elder, Keyword::Reach));
    let i = mana_ability(&s, elder);
    let s = activate_for_mana(&s, P0, elder, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Campsite Cuisine: "Whenever this enchantment or a legendary creature you
/// control enters, create a Food token."
#[test]
fn campsite_cuisine_makes_food() {
    let foods = |s: &GameState| {
        s.permanents_controlled_by(P0)
            .iter()
            .filter(|id| s.characteristics(**id).unwrap().has_subtype("Food"))
            .count()
    };
    let s = Scenario::new()
        .hand(
            P0,
            &[CAMPSITE_CUISINE, MAESTER_SEYMOUR, BEAR_CUB, SPHERE_GRID],
        )
        .mana(P0, ManaType::Green, 9)
        .build();
    let pool = Payment::from_pool;
    let s = resolve_stack(&cast(&s, P0, &CAMPSITE_CUISINE, vec![], pool()));
    assert_eq!(foods(&s), 1);
    let cub = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    assert_eq!(foods(&cub), 1, "not legendary");
    let grid = resolve_stack(&cast(&s, P0, &SPHERE_GRID, vec![], pool()));
    assert_eq!(foods(&grid), 1, "another enchantment");
    let seymour = resolve_stack(&cast(&s, P0, &MAESTER_SEYMOUR, vec![], pool()));
    assert_eq!(foods(&seymour), 2);
}

/// Campsite Cuisine: "Whenever you attack, you may sacrifice X Foods. When
/// you do, up to X target attacking creatures each get +3/+3 and gain
/// trample and indestructible until end of turn." Any Food, not only a
/// token; X is how many are sacrificed.
#[test]
fn campsite_cuisine_feeds_the_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAMPSITE_CUISINE, BEAR_CUB, HILL_GIANT, MEMNITE])
        .battlefield(P0, &[GOLDEN_EGG, GOLDEN_EGG, SOL_RING])
        .battlefield(P1, &[GOLDEN_EGG])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let memnite = bf(&s, P0, &MEMNITE);
    let eggs = s.find_all_on_battlefield(P0, &GOLDEN_EGG);
    let s = attack(&s, P0, &[cub, giant], P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    let none = choose(&s, P0, vec![]);
    assert!(none.stack.is_empty() && none.pending.is_none());
    assert!(refused_choice(&s, vec![bf(&s, P0, &SOL_RING)]));
    assert!(refused_choice(&s, vec![bf(&s, P1, &GOLDEN_EGG)]));

    let one = choose(&s, P0, vec![eggs[0]]);
    assert_eq!(one.find_all_on_battlefield(P0, &GOLDEN_EGG).len(), 1);
    assert!(refused_targets(&one, vec![obj(cub), obj(giant)]), "up to X");
    assert!(refused_targets(&one, vec![obj(memnite)]), "attacking");

    let two = choose(&s, P0, eggs.clone());
    let nobody = resolve_top(&choose_targets(&two, P0, vec![]));
    assert_eq!(pt(&nobody, cub), (2, 2));
    let fed = resolve_top(&choose_targets(&two, P0, vec![obj(cub), obj(giant)]));
    assert_eq!((pt(&fed, cub), pt(&fed, giant)), ((5, 5), (6, 6)));
    for id in [cub, giant] {
        assert!(fed.has_keyword(id, Keyword::Trample));
        assert!(fed.has_keyword(id, Keyword::Indestructible));
    }
    let next = advance_until(&fed, |s| s.turn.active_player == P1);
    assert_eq!(pt(&next, cub), (2, 2));
    assert!(!next.has_keyword(cub, Keyword::Indestructible));
}

/// Lifestream's Blessing: "Draw X cards, where X is the greatest power among
/// creatures you controlled as you cast this spell": not as it resolves, and
/// no life when cast from hand.
#[test]
fn lifestreams_blessing_counts_as_it_is_cast() {
    let s = Scenario::new()
        .hand(P0, &[LIFESTREAMS_BLESSING, SHOCK])
        .battlefield(P0, &[BEAR_CUB, ORNITHOPTER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 8)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let pool = Payment::from_pool;
    let green = Payment {
        mana_sources: vec![],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &LIFESTREAMS_BLESSING, vec![], green);
    let s = cast(&s, P0, &SHOCK, vec![obj(cub)], pool());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 20);
}

/// Lifestream's Blessing with no creatures: nothing.
#[test]
fn lifestreams_blessing_with_no_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LIFESTREAMS_BLESSING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 6)
        .unknown_library(P0, 8)
        .build();
    let s = cast(&s, P0, &LIFESTREAMS_BLESSING, vec![], Payment::from_pool());
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 0);
}

/// Lifestream's Blessing: "Foretell {4}{G}"; "If this spell was cast from
/// exile, you gain twice X life." An instant, so already on the opponent's
/// turn.
#[test]
fn lifestreams_blessing_foretold_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[LIFESTREAMS_BLESSING])
        .battlefield(P0, &[FOREST; 5])
        .battlefield(P0, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let card = s.find_in_hand(P0, &LIFESTREAMS_BLESSING).unwrap();
    let foretell = GameAction::Foretell {
        player: P0,
        card,
        payment: Payment::tap(&lands[..2]),
    };
    let s = act(&s, foretell);
    let card = exiled(&s, &LIFESTREAMS_BLESSING);
    let foretold = |lands: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(lands)
    };
    assert!(cast_from(&s, P0, card, vec![], foretold(&lands[2..])).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], foretold(&lands)).unwrap());
    assert_eq!(s.player(P0).hand.len(), hand + 3);
    assert_eq!(s.player(P0).life, 26);
}

/// Maester Seymour: "At the beginning of combat on your turn, put a number
/// of +1/+1 counters equal to Maester Seymour's power on another target
/// creature you control."
#[test]
fn maester_seymour_strengthens_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MAESTER_SEYMOUR, BEAR_CUB, SWAMP, SWAMP, SWAMP])
        .counters(P0, &MAESTER_SEYMOUR, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MURDER])
        .build();
    let seymour = bf(&s, P0, &MAESTER_SEYMOUR);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(refused_targets(&s, vec![obj(seymour)]), "another");
    assert!(refused_targets(&s, vec![obj(bf(&s, P1, &HILL_GIANT))]));
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    assert_eq!(plus_ones(&resolve_top(&s), cub), 3);
    // Gone by then: its power as it last existed.
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &MURDER, vec![obj(seymour)], Payment::tap(&swamps));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MAESTER_SEYMOUR).is_none());
    assert_eq!(plus_ones(&resolve_top(&s), cub), 3);
}

/// Maester Seymour: "{3}{G}{G}: Monstrosity X, where X is the number of
/// counters among creatures you control": of every kind, on yours only, and
/// once.
#[test]
fn maester_seymour_becomes_monstrous() {
    let s = Scenario::new()
        .battlefield(P0, &[MAESTER_SEYMOUR, BEAR_CUB, SOL_RING])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::shield(), 1)
        .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 5)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 4)
        .mana(P0, ManaType::Green, 10)
        .build();
    let seymour = bf(&s, P0, &MAESTER_SEYMOUR);
    let s = resolve_top(&use_ability(&s, P0, &MAESTER_SEYMOUR, "Monstrosity", vec![]).unwrap());
    assert_eq!(plus_ones(&s, seymour), 3);
    assert!(is_monstrous(&s, seymour));
    let s = resolve_top(&use_ability(&s, P0, &MAESTER_SEYMOUR, "Monstrosity", vec![]).unwrap());
    assert_eq!(plus_ones(&s, seymour), 3, "already monstrous");
}

/// Maester Seymour: with no counters it still becomes monstrous.
#[test]
fn maester_seymour_monstrosity_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[MAESTER_SEYMOUR])
        .mana(P0, ManaType::Green, 5)
        .build();
    let seymour = bf(&s, P0, &MAESTER_SEYMOUR);
    let s = resolve_top(&use_ability(&s, P0, &MAESTER_SEYMOUR, "Monstrosity", vec![]).unwrap());
    assert_eq!(plus_ones(&s, seymour), 0);
    assert!(is_monstrous(&s, seymour));
}

/// Sphere Grid: "Whenever a creature you control deals combat damage to a
/// player, put a +1/+1 counter on that creature. Unlock Ability — Creatures
/// you control with +1/+1 counters on them have reach and trample."
#[test]
fn sphere_grid_rewards_each_creature_that_connects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPHERE_GRID, BEAR_CUB, HILL_GIANT, MEMNITE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let memnite = bf(&s, P0, &MEMNITE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(cub, Keyword::Reach));
    let s = to_declare_blockers(&attack(&s, P0, &[cub, giant, memnite], P1));
    let s = block(&s, P1, bears, memnite);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "one for each");
    let s = resolve_stack(&s);
    for id in [cub, giant] {
        assert_eq!(plus_ones(&s, id), 1);
        assert!(s.has_keyword(id, Keyword::Reach));
        assert!(s.has_keyword(id, Keyword::Trample));
    }
    assert!(!s.has_keyword(bears, Keyword::Reach), "not theirs");
}

/// Summon: Magus Sisters: "I, II, III — Choose one at random — • Combine
/// Powers! — Put three +1/+1 counters on target creature. • Defense! — Put a
/// shield counter on target creature. You gain 3 life. • Fight! — This
/// creature fights up to one target creature an opponent controls. / Haste"
#[test]
fn summon_magus_sisters_choose_at_random() {
    let mut seen = [0; 3];
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[SUMMON_MAGUS_SISTERS])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = cast(&s, P0, &SUMMON_MAGUS_SISTERS, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let sisters = bf(&s, P0, &SUMMON_MAGUS_SISTERS);
        let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
        assert_eq!(pt(&s, sisters), (5, 5));
        assert!(s.has_keyword(sisters, Keyword::Haste));
        // Only the third mode takes no target.
        if !refused_targets(&s, vec![]) {
            assert!(refused_targets(&s, vec![obj(cub)]), "an opponent's");
            let nobody = resolve_top(&choose_targets(&s, P0, vec![]));
            assert_eq!(nobody.object(sisters).unwrap().damage, 0);
            let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
            assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
            assert_eq!(s.object(sisters).unwrap().damage, 3);
            seen[2] += 1;
            continue;
        }
        let theirs = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
        if s.player(P0).life == 23 {
            let shields = |s: &GameState, id| {
                s.object(id)
                    .unwrap()
                    .counters
                    .get(&CounterKind::shield())
                    .copied()
            };
            assert_eq!(shields(&s, cub), Some(1));
            assert_eq!(shields(&theirs, giant), Some(1), "any creature");
            assert_eq!(plus_ones(&s, cub), 0);
            seen[1] += 1;
        } else {
            assert_eq!(plus_ones(&s, cub), 3);
            assert_eq!(plus_ones(&theirs, giant), 3);
            seen[0] += 1;
        }
    }
    assert!(seen.iter().all(|n| *n > 3), "{seen:?}");
}

/// Summon: Magus Sisters: again for the third counter, then it's sacrificed.
#[test]
fn summon_magus_sisters_leave_after_the_third_chapter() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[SUMMON_MAGUS_SISTERS])
        .counters(P0, &SUMMON_MAGUS_SISTERS, CounterKind::lore(), 1)
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let sisters = bf(&s, P0, &SUMMON_MAGUS_SISTERS);
    let targets = if refused_targets(&s, vec![]) {
        vec![obj(sisters)]
    } else {
        vec![]
    };
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert!(s.find_in_graveyard(P0, &SUMMON_MAGUS_SISTERS).is_some());
}

/// Summoning Materia, on `worn`, over a library with `top` on top.
fn materia(worn: Option<&OracleId>, top: &OracleId) -> GameState {
    let s = Scenario::new().library(P0, &[top.clone(), HILL_GIANT]);
    let s = match worn {
        Some(card) => {
            s.battlefield(P0, std::slice::from_ref(card))
                .attached(P0, &SUMMONING_MATERIA, P0, card)
        }
        None => s.battlefield(P0, &[SUMMONING_MATERIA]),
    };
    s.battlefield(P0, &[FOREST; 4]).build()
}

/// Summoning Materia: "You may look at the top card of your library any
/// time. As long as this Equipment is attached to a creature, you may cast
/// creature spells from the top of your library."
#[test]
fn summoning_materia_casts_creatures_from_the_library() {
    let cast_top = |s: &GameState| {
        let card = s.player(P0).library[0];
        let lands = s.find_all_on_battlefield(P0, &FOREST);
        cast_from(s, P0, card, vec![], Payment::tap(&lands[..2]))
    };
    let s = materia(Some(&BEAR_CUB), &GRIZZLY_BEARS);
    let second = s.player(P0).library[1];
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    assert!(cast_from(&s, P0, second, vec![], Payment::tap(&lands)).is_err());
    let s = resolve_top(&cast_top(&s).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);

    assert!(
        cast_top(&materia(None, &GRIZZLY_BEARS)).is_err(),
        "unattached"
    );
    assert!(cast_top(&materia(Some(&BEAR_CUB), &SOL_RING)).is_err());
    let land = materia(Some(&BEAR_CUB), &FOREST);
    let card = land.player(P0).library[0];
    let play = GameAction::play_land(P0, card).build();
    assert!(apply(&land, play, &ApplyFlags::NONE).is_err());
    // Attached or not, you may look.
    for s in [land, materia(None, &GRIZZLY_BEARS)] {
        let top = s.player(P0).library[0];
        assert!(s.visible_to(top, P0), "you may look");
        assert!(!s.visible_to(top, P1));
        assert!(!s.visible_to(s.player(P0).library[1], P0));
    }
}

/// Summoning Materia: an adventurer card only as the creature spell.
#[test]
fn summoning_materia_doesnt_cast_an_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SUMMONING_MATERIA, P0, &BEAR_CUB)
        .library(P0, &[BONECRUSHER_GIANT_STOMP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.player(P0).library[0];
    let stomp = GameAction::cast(P0, card)
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .adventure(true)
        .build();
    assert!(apply(&s, stomp, &ApplyFlags::NONE).is_err());
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

/// Summoning Materia: "Equipped creature gets +2/+2 and has vigilance and
/// "{T}: Add {G}." Equip {2}"
#[test]
fn summoning_materia_equips() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMONING_MATERIA, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = use_ability(&s, P0, &SUMMONING_MATERIA, "Equip", vec![obj(cub)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, cub), (4, 4));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    let i = mana_ability(&s, cub);
    let s = activate(&s, P0, cub, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Tromell: "Each other nontoken creature you control enters with an
/// additional +1/+1 counter on it."
#[test]
fn tromell_gives_entering_creatures_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[TROMELL_SEYMOURS_BUTLER, BEAR_CUB, RAISE_THE_ALARM])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 2)
        .build();
    let pool = Payment::from_pool;
    let s = resolve_top(&cast(&s, P0, &TROMELL_SEYMOURS_BUTLER, vec![], pool()));
    assert_eq!(plus_ones(&s, bf(&s, P0, &TROMELL_SEYMOURS_BUTLER)), 0);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    assert_eq!(plus_ones(&s, bf(&s, P0, &BEAR_CUB)), 1);
    assert_eq!(plus_ones(&s, bf(&s, P0, &HILL_GIANT)), 0);
    let before = s.permanents_controlled_by(P0).len();
    let s = resolve_top(&cast(&s, P0, &RAISE_THE_ALARM, vec![], pool()));
    let mine = s.permanents_controlled_by(P0);
    assert_eq!(mine.len(), before + 2);
    for token in &mine[before..] {
        assert_eq!(plus_ones(&s, *token), 0);
    }
}

/// Tromell: "{1}, {T}: Proliferate X times, where X is the number of
/// nontoken creatures you control that entered this turn." You choose anew
/// each time.
#[test]
fn tromell_proliferates_for_each_new_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TROMELL_SEYMOURS_BUTLER, SOL_RING])
        .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 1)
        .hand(P0, &[BEAR_CUB, GRIZZLY_BEARS, RAISE_THE_ALARM])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 2)
        .build();
    let pool = Payment::from_pool;
    let proliferate = |s: &GameState| {
        let s = use_ability(s, P0, &TROMELL_SEYMOURS_BUTLER, "Proliferate", vec![]).unwrap();
        resolve_top(&s)
    };
    let ring = bf(&s, P0, &SOL_RING);
    let charge =
        |s: &GameState| s.object(ring).unwrap().counters[&CounterKind::Named("charge".into())];
    let none = proliferate(&s);
    assert!(none.pending.is_none());
    assert_eq!(charge(&none), 1, "nothing entered");

    let s = resolve_top(&cast(&s, P0, &RAISE_THE_ALARM, vec![], pool()));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], pool()));
    let (cub, bears) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &GRIZZLY_BEARS));
    let s = proliferate(&s);
    let s = choose_targets(&s, P0, vec![obj(cub), obj(ring)]);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "twice");
    assert_eq!((plus_ones(&s, cub), plus_ones(&s, bears)), (3, 1));
    assert_eq!(charge(&s), 2);
}

/// Yuna's Decision, a mode chosen, over a hand and graveyard.
fn yunas_decision(creatures: &[OracleId], mode: usize, targets: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(
            P0,
            &[YUNAS_DECISION, SERRA_ANGEL, HILL_GIANT, SHOCK, ISLAND],
        )
        .hand(P0, &[DRYAD_ARBOR])
        .graveyard(P0, &[SOL_RING, FOREST, DIVINATION])
        .battlefield(P0, creatures)
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let targets = targets
        .iter()
        .map(|c| obj(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let s = cast_mode(
        &s,
        P0,
        &YUNAS_DECISION,
        targets,
        Payment::from_pool(),
        Some(mode),
    );
    resolve_top(&s)
}

/// Yuna's Decision: "Continue the Pilgrimage — Sacrifice a creature. If you
/// do, draw a card, then you may put a creature card and/or a land card from
/// your hand onto the battlefield."
#[test]
fn yunas_decision_continues_the_pilgrimage() {
    let s = yunas_decision(&[BEAR_CUB], 0, &[]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let card = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    // The land just drawn too.
    let both = choose(&s, P0, vec![card(&SERRA_ANGEL), card(&PLAINS)]);
    assert!(both.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(both.find_on_battlefield(P0, &PLAINS).is_some());
    let one = choose(&s, P0, vec![card(&HILL_GIANT)]);
    assert!(one.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let none = choose(&s, P0, vec![]);
    assert!(none.permanents_controlled_by(P0).is_empty());
    assert_eq!(none.player(P0).hand.len(), 6);
    // Dryad Arbor is both: the creature card with a land, or the land card
    // with a creature.
    let arbor = choose(&s, P0, vec![card(&DRYAD_ARBOR), card(&SERRA_ANGEL)]);
    assert_eq!(arbor.permanents_controlled_by(P0).len(), 2);
    assert!(refused_choice(
        &s,
        vec![card(&SERRA_ANGEL), card(&HILL_GIANT)]
    ));
    assert!(refused_choice(&s, vec![card(&PLAINS), card(&ISLAND)]));
    assert!(refused_choice(&s, vec![card(&SHOCK)]));
}

/// Yuna's Decision: sacrificing isn't optional, but with no creature
/// nothing happens; with several you choose.
#[test]
fn yunas_decision_needs_a_creature_to_sacrifice() {
    let s = yunas_decision(&[SOL_RING], 0, &[]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 1, "no card drawn");
    let s = yunas_decision(&[BEAR_CUB, GRIZZLY_BEARS], 0, &[]);
    assert!(refused_choice(&s, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 0);
}

/// Yuna's Decision: "Find Another Way — Return one or two target permanent
/// cards from your graveyard to your hand."
#[test]
fn yunas_decision_finds_another_way() {
    let s = yunas_decision(&[], 1, &[SOL_RING, FOREST]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = yunas_decision(&[], 1, &[SOL_RING]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());

    let s = Scenario::new()
        .hand(P0, &[YUNAS_DECISION])
        .graveyard(P0, &[SOL_RING, DIVINATION])
        .mana(P0, ManaType::Green, 4)
        .build();
    let ring = obj(s.find_in_graveyard(P0, &SOL_RING).unwrap());
    let divination = obj(s.find_in_graveyard(P0, &DIVINATION).unwrap());
    let card = s.find_in_hand(P0, &YUNAS_DECISION).unwrap();
    for wrong in [vec![], vec![divination], vec![ring, ring]] {
        let action = GameAction::cast(P0, card)
            .targets(wrong)
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build();
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
}

/// Yuna's Whistle cast over this library, resolved.
fn yunas_whistle(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[YUNAS_WHISTLE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, library)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &YUNAS_WHISTLE, vec![], Payment::from_pool());
    resolve_top(&s)
}

/// Yuna's Whistle: "Reveal cards from the top of your library until you
/// reveal a creature card. Put that card into your hand and the rest on the
/// bottom of your library in a random order. When you reveal a creature card
/// this way, put X +1/+1 counters on target creature you control, where X is
/// the mana value of that card."
#[test]
fn yunas_whistle_finds_a_creature_and_grows_another() {
    let s = yunas_whistle(&[FOREST, SHOCK, SERRA_ANGEL, HILL_GIANT]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(find_in_library(&s, P0, &HILL_GIANT), Some(library[0]));
    assert!(refused_targets(&s, vec![obj(bf(&s, P1, &GRIZZLY_BEARS))]));
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(plus_ones(&s, cub), 5);
}

/// Yuna's Whistle: {X} is 0 in the card's mana value; with no creature card
/// in the library, nothing is found and nothing triggers.
#[test]
fn yunas_whistle_with_x_and_without_a_creature() {
    let s = yunas_whistle(&[FERAL_HYDRA]);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(plus_ones(&s, cub), 1);
    let s = yunas_whistle(&[FOREST, SHOCK]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// "The first activated ability you activate during your turn that targets a
/// creature you control costs {2} less to activate. Whenever one or more
/// creatures you control become the target of an activated ability, draw a
/// card. This ability triggers only once each turn."
#[test]
fn professor_hojo_experiments_on_your_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PROFESSOR_HOJO,
                SAVANNAH_LIONS,
                VULSHOK_MORNINGSTAR,
                PRODIGAL_SORCERER,
            ],
        )
        .battlefield(P1, &[HILL_GIANT, VULSHOK_MORNINGSTAR])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let on = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    let hojo = on(&PROFESSOR_HOJO);
    let lions = on(&SAVANNAH_LIONS);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let equip = |s: &GameState, p: PlayerId, target, mana| {
        let mut s = s.clone();
        s.players[p.0 as usize]
            .mana_pool
            .add(ManaType::Colorless, mana);
        let star = s.find_on_battlefield(p, &VULSHOK_MORNINGSTAR).unwrap();
        let i = ability_index(&s, star, "Equip");
        activate(&s, p, star, i, vec![obj(target)], Payment::from_pool())
    };
    let hand = |s: &GameState| s.player(P0).hand.len();
    // An ability that targets something else doesn't use up the discount, and
    // draws nothing.
    let ping = activate(
        &s,
        P0,
        on(&PRODIGAL_SORCERER),
        0,
        vec![obj(giant)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(ping.stack.len(), 1);
    let s = resolve_stack(&ping);
    let first = equip(&s, P0, lions, 0).expect("{2} is free");
    assert_eq!(first.stack.len(), 2);
    let s = resolve_top(&first);
    assert_eq!(
        (hand(&s), s.stack.len()),
        (1, 1),
        "before the equip ability"
    );
    let s = resolve_stack(&s);
    assert_eq!(s.power(lions), Some(4));
    // The second costs {2}, and draws nothing this turn.
    assert!(equip(&s, P0, hojo, 1).is_err());
    let s = resolve_stack(&equip(&s, P0, hojo, 2).unwrap());
    assert_eq!((s.power(hojo), hand(&s)), (Some(4), 1));
    // On the opponent's turn: their own creature is no reason to draw.
    let theirs = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    assert!(
        equip(&theirs, P1, giant, 0).is_err(),
        "only yours are cheaper"
    );
    let theirs = equip(&theirs, P1, giant, 2).unwrap();
    assert_eq!(theirs.stack.len(), 1);
    // The next turn, both once more.
    let mine = advance_until(&theirs, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let before = hand(&mine);
    let s = resolve_stack(&equip(&mine, P0, lions, 0).unwrap());
    assert_eq!((s.power(lions), hand(&s)), (Some(4), before + 1));
}

/// Tromell, the ruling: X counts nontoken creatures that entered this turn,
/// "doesn't matter if they were creatures when they entered or who controlled
/// them when they entered".
#[test]
fn tromell_counts_whatever_entered_this_turn() {
    let s = Scenario::new()
        .active_player(P0)
        .battlefield(P0, &[TROMELL_SEYMOURS_BUTLER, SOL_RING])
        .counters(P0, &SOL_RING, CounterKind::Named("charge".into()), 1)
        .hand(P0, &[MUTAVAULT, ACT_OF_TREASON])
        .hand(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let flash = CardDefinition::instant(OracleId::new("test-drop"), "Test Drop", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
    );
    let s = Scenario::new().card_in_hand(P1, flash).add_to(&s);
    let drop = s.find_in_hand_named(P1, "Test Drop").unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast_from(&s, P1, drop, vec![], Payment::default()).unwrap());
    let thopter = bf(&s, P1, &ORNITHOPTER);
    assert_eq!(plus_ones(&s, thopter), 0, "not a creature you control");
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACT_OF_TREASON,
        vec![obj(thopter)],
        Payment::from_pool(),
    ));
    let s = play_land(&s, P0, &MUTAVAULT);
    let vault = bf(&s, P0, &MUTAVAULT);
    assert_eq!(plus_ones(&s, vault), 0);
    let i = ability_index(&s, vault, "becomes a 2/2");
    let s = resolve_top(&activate(&s, P0, vault, i, vec![], Payment::from_pool()).unwrap());
    let i = ability_index(&s, bf(&s, P0, &TROMELL_SEYMOURS_BUTLER), "Proliferate");
    let tromell = bf(&s, P0, &TROMELL_SEYMOURS_BUTLER);
    let s = resolve_top(&activate(&s, P0, tromell, i, vec![], Payment::from_pool()).unwrap());
    let ring = bf(&s, P0, &SOL_RING);
    let s = choose_targets(&s, P0, vec![obj(ring)]);
    let s = choose_targets(&s, P0, vec![obj(ring)]);
    assert!(s.pending.is_none(), "twice");
}
