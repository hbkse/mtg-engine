//! The puzzle solver (`mtg_engine_solver`) on small positions: the moves it
//! tries and the opponent it plays against.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::lookups::{Kinds, Lookups};
use mtg_engine::queries::TargetQuery;
use mtg_engine::*;
use mtg_engine_solver::blocking::sensible_assignment;
use mtg_engine_solver::play::settle;
use mtg_engine_solver::position::Position;
use mtg_engine_solver::targets::{MAX_TARGET_VECTORS, target_vectors};
use mtg_engine_solver::{Options, Search, gaps::Gaps, moves};

fn body(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Soldier"],
        power,
        toughness,
    )
}

fn bander(name: &str, power: i32, toughness: i32) -> CardDefinition {
    body(name, power, toughness).with_keywords(&[Keyword::Banding])
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name).unwrap()
}

/// Rule 702.22c: every way to attack in bands is tried, once each.
#[test]
fn attacks_are_tried_in_every_band() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, bander("A", 1, 1))
        .permanent(P0, body("C", 1, 1))
        .permanent(P0, body("D", 1, 1))
        .build();
    let mut gaps = Gaps::default();
    let ctx = moves::Context::of(&s);
    let tried = moves::moves(&s, &ctx, &mut gaps);
    let mut bands: Vec<(usize, Vec<Vec<ObjectId>>)> = tried
        .iter()
        .map(|m| match &m.action {
            GameAction::DeclareAttackers {
                attackers, bands, ..
            } => (attackers.len(), bands.clone()),
            other => panic!("{other:?}"),
        })
        .collect();
    let [a, c, d] = ["A", "C", "D"].map(|n| named(&s, P0, n));
    bands.sort();
    let mut expected = vec![(0, vec![])];
    expected.extend(vec![(1, vec![]); 3]);
    expected.extend(vec![(2, vec![]); 3]);
    expected.extend([(2, vec![vec![a, c]]), (2, vec![vec![a, d]])]);
    expected.push((3, vec![]));
    expected.extend([(3, vec![vec![a, c]]), (3, vec![vec![a, d]])]);
    expected.sort();
    assert_eq!(bands, expected);
    assert!(gaps.0.is_empty(), "{:?}", gaps.0);
}

/// A win only a band makes: "attacking creatures banded with this gain
/// trample", as Urza's Engine has it.
#[test]
fn a_band_wins() {
    let position = |banding: bool| {
        let engine = body("Engine", 1, 5).with_ability(Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::creature().banded_with(ObjectFilter::attached_self()),
                ),
                Keyword::Trample,
            ),
        ));
        let engine = if banding {
            engine.with_keywords(&[Keyword::Banding])
        } else {
            engine
        };
        Scenario::new()
            .permanent(P0, engine)
            .permanent(P0, body("Wurm", 7, 7))
            .permanent(P1, body("Wall", 0, 3))
            .permanent(P1, body("Fence", 0, 3))
            .life(P1, 2)
            .build()
    };
    for banding in [true, false] {
        let report = Search::new(position(banding), Options::default()).run();
        assert_eq!(report.win, banding);
        assert!(report.exhaustive, "{:?}", report.gaps);
    }
}

/// Rule 702.22j: the opponent divides the damage of an attacker their
/// creature with banding blocks, and lets as little of theirs die as they
/// can: all of it to one that survives, or else to the one with the least
/// power.
#[test]
fn the_opponent_spares_what_it_can() {
    let after = |power: i32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, body("Big", power, 9))
            .permanent(P1, bander("A", 2, 2))
            .permanent(P1, body("C", 1, 3))
            .permanent(P1, body("D", 1, 6))
            .build();
        let big = named(&s, P0, "Big");
        let blockers = ["A", "C", "D"].map(|n| (named(&s, P1, n), big));
        let s = to_declare_blockers(&attack(&s, P0, &[big], P1));
        let s = try_declare_blocks(&s, P1, &blockers).unwrap();
        let s = advance_until(&s, |s| s.pending.is_some());
        let chosen = sensible_assignment(&s, s.pending.as_ref().unwrap());
        assert_eq!(chosen.len(), 1);
        let s = settle(s).map_err(|_| "refused").unwrap();
        ["A", "C", "D"].map(|n| s.find_on_battlefield_named(P1, n).is_some())
    };
    assert_eq!(after(5), [true, true, true], "D survives 5");
    assert_eq!(after(6), [true, false, true], "C has the least power");
}

/// What the opponent would be asked in their own turn is past the deadline:
/// it doesn't keep a search from being a proof.
#[test]
fn choices_after_the_deadline_are_not_the_opponents() {
    let pinger = body("Pinger", 1, 1).with_ability(Ability::triggered(
        Trigger::your_upkeep(),
        vec![TargetSpec::creature()],
        Effect::damage(1, 0),
    ));
    let s = Scenario::new()
        .permanent(P1, pinger)
        .permanent(P1, body("Other", 0, 9))
        .unknown_library(P1, 5)
        .build();
    let report = Search::new(s, Options::default()).run();
    assert!(!report.win);
    assert!(
        report.opponent_asked.is_empty(),
        "{:?}",
        report.opponent_asked
    );
    assert!(report.exhaustive, "{:?}", report.gaps);
}

/// `Options::without` leaves out the moves it names: a search that then
/// finds no win proves that every win makes one of them.
#[test]
fn a_move_left_out() {
    let solve = |without: &[&str]| {
        let s = Scenario::new()
            .battlefield(P0, &[MOUNTAIN])
            .hand(P0, &[LIGHTNING_BOLT])
            .life(P1, 3)
            .build();
        let options = Options {
            without: without.iter().map(|w| w.to_string()).collect(),
            ..Options::default()
        };
        let report = Search::new(s, options).run();
        assert!(report.exhaustive, "{:?}", report.gaps);
        report.win
    };
    assert!(solve(&[]));
    assert!(!solve(&["cast Lightning Bolt → opponent"]));
    assert!(solve(&["cast Lightning Bolt → you"]));
}

/// Mana isn't floated ahead of a resolution that only leads to choosing
/// targets for a triggered ability: the land can be tapped once they're
/// chosen, with the ability on the stack.
#[test]
fn no_mana_floated_before_a_triggers_targets() {
    let mirror = body("Mirror", 0, 9).with_ability(Ability::triggered(
        Trigger::dealt_damage(ObjectFilter::attached_self()),
        vec![TargetSpec::any_target()],
        Effect::damage(1, 0),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .permanent(P0, mirror)
        .build();
    let mirror = named(&s, P0, "Mirror");
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mirror)],
        Payment::tap(&[mountain]),
    );
    let tried = moves::moves(&s, &moves::Context::of(&s), &mut Gaps::default());
    let actions: Vec<_> = tried.iter().map(|m| &m.action).collect();
    assert_eq!(actions, [&GameAction::pass(P0)]);
}

/// Mana isn't floated ahead of a resolution it changes nothing about, though
/// the turn's history then has the two in the other order; it is ahead of
/// one that takes the land away.
#[test]
fn mana_floated_only_ahead_of_what_it_matters_to() {
    let floats = |card: &OracleId, at_the_land: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, std::slice::from_ref(card))
            .build();
        let lands: Vec<_> = s.battlefield.clone();
        let cost = if at_the_land { 3 } else { 1 };
        let target = if at_the_land {
            Target::Object(lands[3])
        } else {
            Target::Player(P1)
        };
        let s = cast(&s, P0, card, vec![target], Payment::tap(&lands[..cost]));
        moves::moves(&s, &moves::Context::of(&s), &mut Gaps::default()).len() > 1
    };
    assert!(!floats(&LIGHTNING_BOLT, false));
    assert!(floats(&STONE_RAIN, true));
}

/// Two spells on the stack that differ only in the mode chosen are
/// different positions.
#[test]
fn a_mode_is_not_taken_for_another() {
    let drain = |n: i32| {
        let lose = Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: n.into(),
        };
        (vec![], lose)
    };
    let modes = vec![drain(1), drain(2), drain(3), drain(4)];
    let charm = CardDefinition::sorcery(OracleId::new("test-charm"), "Charm", "{0}").modal(modes);
    let mut s = Scenario::new().card_in_hand(P0, charm).build();
    // As late in a game, where no timestamp is as low as a mode's number.
    s.next_timestamp += 1000;
    for o in s.objects.values_mut() {
        o.timestamp += 1000;
    }
    let card = s.player(P0).hand[0];
    let keys: std::collections::BTreeSet<_> = (0..4)
        .map(|mode| {
            let action = GameAction::cast(P0, card).mode(mode).build();
            let cast = apply(&s, action, &ApplyFlags::default()).unwrap();
            mtg_engine_solver::canon::key(&cast)
        })
        .collect();
    assert_eq!(keys.len(), 4);
}

fn free_sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![], effect)
}

fn opponent_loses(amount: impl Into<Amount>) -> Effect {
    Effect::LoseLife {
        player: PlayerRef::EachOpponent,
        amount: amount.into(),
    }
}

/// The keys of the two orders of casting two sorceries, each resolving
/// before the next is cast, where `keep` was looked up.
fn both_orders(keep: Lookups) -> [u128; 2] {
    let s = Scenario::new()
        .card_in_hand(P0, free_sorcery("Gain", Effect::gain_life(1)))
        .card_in_hand(P0, free_sorcery("Drain", opponent_loses(1)))
        .build();
    let position = Position {
        canon: Default::default(),
        keep,
    };
    let hand = s.player(P0).hand.clone();
    [[0, 1], [1, 0]].map(|order| {
        let done = order.iter().fold(s.clone(), |s, i| {
            let flags = mtg_engine_solver::play::flags();
            let cast = apply(&s, GameAction::cast(P0, hand[*i]).build(), &flags).unwrap();
            apply(&cast, GameAction::pass(P0), &flags).unwrap()
        });
        position.key(&done)
    })
}

/// The same spells cast in another order lead to the same position, until
/// something asks in which order it was.
#[test]
fn an_order_nothing_asks_about_is_no_difference() {
    let same = |keep| {
        let [a, b] = both_orders(keep);
        a == b
    };
    let cast = Kinds::of(EventKind::SpellCast);
    assert!(same(Lookups::NONE));
    assert!(same(Lookups {
        kinds: cast,
        ..Lookups::NONE
    }));
    assert!(!same(Lookups {
        kinds: cast,
        ordered: cast,
        ..Lookups::NONE
    }));
    assert!(!same(Lookups {
        graveyard_order: true,
        ..Lookups::NONE
    }));
    assert!(!same(Lookups::ALL));
}

/// A search notices when a card asks what happened this turn, and tells
/// apart the positions where the answer differs: the win needs both other
/// spells cast first, which nothing else in the position shows.
#[test]
fn what_a_card_asks_about_is_kept() {
    let storm = |spells: usize| {
        let count = Amount::spells_cast_this_turn(ObjectFilter::spell());
        let mut s = Scenario::new()
            .card_in_hand(P0, free_sorcery("Count", opponent_loses(count)))
            .life(P1, 3);
        for name in ["One", "Two"].iter().take(spells) {
            // Gone without a trace but in the turn's record.
            let nothing = free_sorcery(name, Effect::seq(vec![]));
            s = s.card_in_hand(P0, nothing);
        }
        let options = Options {
            check_merges: 1,
            ..Options::default()
        };
        Search::new(s.build(), options).run()
    };
    for (spells, win) in [(1, false), (2, true)] {
        let report = storm(spells);
        assert_eq!(report.win, win);
        assert!(report.exhaustive, "{:?}", report.gaps);
        assert!(report.kept.kinds.has(EventKind::SpellCast));
        assert_eq!(report.merges.wrong, 0);
    }
}

/// An ability whose cost uses something up is activated as often as that
/// lasts, however little else it costs.
#[test]
fn counters_are_removed_as_often_as_there_are_any() {
    let cost = Cost::RemoveCounters {
        counter: CounterKind::PlusOnePlusOne,
        count: 1,
    };
    let drains = body("Drains", 1, 1).with_ability(Ability::activated(
        vec![cost],
        vec![],
        opponent_loses(1),
    ));
    let mut s = Scenario::new().permanent(P0, drains).life(P1, 5).build();
    let id = named(&s, P0, "Drains");
    let counters = &mut s.object_mut(id).unwrap().counters;
    counters.insert(CounterKind::PlusOnePlusOne, 5);
    let report = Search::new(s, Options::default()).run();
    assert!(report.win && report.exhaustive, "{:?}", report.gaps);
}

/// Going back to a position already on the line leads nowhere new: a search
/// over actions that can be taken for ever ends, and is a proof. A win past
/// such a loop is found from every position on it.
#[test]
fn a_loop_ends() {
    let zero = |effect| {
        let cost = Cost::Mana(ManaCost::parse("{0}").unwrap());
        Ability::activated_sorcery(vec![cost], vec![], effect)
    };
    let loops = |life: i32| {
        let toggle = body("Toggle", 0, 1)
            .with_ability(zero(Effect::Tap(Objects::This)))
            .with_ability(zero(Effect::Untap(Objects::This)));
        let s = Scenario::new()
            .permanent(P0, toggle)
            .card_in_hand(P0, free_sorcery("Drain", opponent_loses(1)))
            .life(P1, life)
            .build();
        let options = Options {
            max_nodes: 3000,
            check_merges: 1,
            ..Options::default()
        };
        Search::new(s, options).run()
    };
    for (life, win) in [(2, false), (1, true)] {
        let report = loops(life);
        assert_eq!(report.win, win);
        assert!(report.cycle_cuts > 0);
        assert!(
            report.exhaustive,
            "{:?} {:?}",
            report.gaps, report.truncated
        );
        assert_eq!(report.merges.wrong, 0);
    }
}

/// Searches `s` twice, every step in full and passing over those that offer
/// nothing the main phase before didn't: both find the same solutions.
fn both_ways(s: &GameState) -> [mtg_engine_solver::Report; 2] {
    let search = |all_steps| {
        let options = Options {
            all_steps,
            check_merges: 1,
            ..Options::default()
        };
        let report = Search::new(s.clone(), options).run();
        assert!(
            report.exhaustive,
            "{:?} {:?}",
            report.gaps, report.truncated
        );
        assert_eq!(report.merges.wrong, 0);
        report
    };
    let [all, few] = [search(true), search(false)];
    assert_eq!(all.win, few.win);
    let solutions = |r: &mtg_engine_solver::Report| {
        let mut solutions: Vec<String> = r
            .signatures
            .iter()
            .map(|(words, _)| words.join("; "))
            .collect();
        solutions.sort();
        solutions
    };
    assert_eq!(solutions(&all), solutions(&few));
    assert_eq!(all.skipped, 0);
    [all, few]
}

fn free_instant(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![], effect)
}

/// What could be done in the end step or at the beginning of combat could
/// have been done in the main phase before: those are passed over, with a
/// win to find or not, and no solution goes missing.
#[test]
fn steps_like_the_main_phase_before_are_passed_over() {
    for life in [3, 4, 5, 6] {
        let s = Scenario::new()
            .permanent(P0, body("Attacker", 2, 2))
            .card_in_hand(P0, free_instant("Bolt", opponent_loses(1)))
            .card_in_hand(P0, free_instant("Drain", opponent_loses(2)))
            .life(P1, life)
            .build();
        let [all, few] = both_ways(&s);
        assert_eq!(few.win, life <= 5);
        if !few.win {
            assert!(few.skipped > 0);
            assert!(few.nodes < all.nodes, "{} {}", few.nodes, all.nodes);
        }
    }
}

/// An ability that can be activated in one step only is found there, and so
/// is a spell that does more in it.
#[test]
fn a_step_something_asks_about_is_searched() {
    for step in [Step::BeginningOfCombat, Step::End] {
        let mut ability = Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            opponent_loses(1),
        );
        let Ability::Activated(a) = &mut ability else {
            unreachable!()
        };
        a.condition = Some(Condition::DuringStep(step));
        a.once_per_turn = true;
        let s = Scenario::new()
            .permanent(P0, body("Timely", 0, 1).with_ability(ability))
            .life(P1, 1)
            .build();
        assert!(both_ways(&s)[1].win);

        let effect = Effect::If {
            condition: Condition::DuringStep(step),
            then: Box::new(opponent_loses(1)),
            otherwise: None,
        };
        let s = Scenario::new()
            .card_in_hand(P0, free_instant("Timely Drain", effect))
            .life(P1, 1)
            .build();
        assert!(both_ways(&s)[1].win);
    }
}

/// A creature sacrificed at the beginning of combat attacks only if it's
/// cast after that: what a step's beginning does tells it from the main
/// phase, also when only a state further on in that phase shows it.
#[test]
fn a_step_that_begins_with_something_is_searched() {
    for step in [Step::BeginningOfCombat, Step::End] {
        let card = CardDefinition::creature(
            OracleId::new("test-Fleeting"),
            "Fleeting",
            "{0}",
            &["Soldier"],
            3,
            3,
        );
        let fleeting = card
            .with_keywords(&[Keyword::Flash, Keyword::Haste])
            .with_ability(Ability::triggered(
                Trigger::step_begins(step, Who::You),
                vec![],
                Effect::sacrifice(Objects::This),
            ));
        let s = Scenario::new()
            .card_in_hand(P0, fleeting)
            .life(P1, 3)
            .build();
        assert!(both_ways(&s)[1].win);
    }
}

/// "Any number of target creatures" on a crowded board has far more sets of
/// targets than fit in memory: the first are listed, and no more made.
#[test]
fn any_number_of_targets_among_a_crowd() {
    let call = CardDefinition::instant(OracleId::new("test-call"), "Call", "{0}").spell(
        vec![TargetSpec::creature().any_number()],
        Effect::LoseLife {
            player: PlayerRef::Controller,
            amount: Amount::TargetsChosen,
        },
    );
    let mut s = Scenario::new().card_in_hand(P0, call);
    for _ in 0..32 {
        s = s.permanent(P1, body("A", 1, 1));
    }
    let s = s.build();
    let query = TargetQuery::spell(s.find_in_hand_named(P0, "Call").unwrap());
    let mut gaps = Gaps::default();
    let all = target_vectors(&s, P0, &query, None, &mut gaps).unwrap();
    assert_eq!(all.len(), MAX_TARGET_VECTORS);
    assert!(!gaps.0.is_empty());
    // None, then each alone, then pairs.
    let sizes: Vec<usize> = all.iter().map(Vec::len).collect();
    assert_eq!(sizes[..34], [vec![0], vec![1; 32], vec![2]].concat());
}
