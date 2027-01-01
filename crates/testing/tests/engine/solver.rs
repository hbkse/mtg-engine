//! The puzzle solver (`mtg_engine_solver`) on small positions: the moves it
//! tries and the opponent it plays against.

use std::collections::BTreeSet;

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::lookups::{Kinds, Lookups};
use mtg_engine::queries::TargetQuery;
use mtg_engine::*;
use mtg_engine_solver::blocking::{opponent_blocks, sensible_assignment};
use mtg_engine_solver::describe::describe;
use mtg_engine_solver::play::{Outcome, outcome, settle};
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

/// What a cost is paid with is said by name, the first objects of a game
/// too, and its amounts and positions as numbers: `Options::without` finds a
/// move by those words.
#[test]
fn what_a_cost_takes_goes_by_its_name() {
    let s = Scenario::new()
        .permanent(P0, body("A", 1, 1))
        .permanent(P0, body("B", 1, 1))
        .permanent(P0, body("C", 1, 1))
        .permanent(P0, body("D", 1, 1))
        .permanent(P0, body("E", 1, 1))
        .build();
    let [a, b, e] = ["A", "B", "E"].map(|n| named(&s, P0, n));
    assert!(a.0 <= 3 && e.0 > 3, "{a:?} {e:?}");
    let said = |cost: AdditionalCost| {
        let action = GameAction::ActivateAbility {
            player: P0,
            source: b,
            ability: 0,
            targets: vec![],
            payment: Payment {
                additional: vec![cost],
                ..Payment::default()
            },
            mana_choice: None,
            x: 0,
            mode: None,
        };
        let words = describe(&s, &action).unwrap();
        words.split_once('[').unwrap().1.to_string()
    };
    assert_eq!(said(AdditionalCost::Return(a)), "Return A]");
    assert_eq!(said(AdditionalCost::Convoke(vec![a, e])), "Convoke [A, E]]");
    assert_eq!(
        said(AdditionalCost::Kicker { times: e.0 }),
        format!("Kicker times {}]", e.0)
    );
    assert_eq!(
        said(AdditionalCost::RemoveCountersOfKind(vec![(
            a,
            CounterKind::PlusOnePlusOne,
            e.0
        )])),
        format!("RemoveCountersOfKind [[A, PlusOnePlusOne, {}]]]", e.0)
    );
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

/// The ways found to cast the only card in hand.
fn ways_to_cast(s: &GameState) -> usize {
    let mut gaps = Gaps::default();
    let tried = moves::moves(s, &moves::Context::of(s), &mut gaps);
    assert!(gaps.is_empty(), "{gaps:?}");
    let casts = |m: &&moves::Move| matches!(m.action, GameAction::CastSpell { .. });
    tried.iter().filter(casts).count()
}

/// A spell that counts the colors of mana spent to cast it.
fn converging(name: &str, cost: &str) -> CardDefinition {
    let colors = Amount::Quantity {
        of: Objects::This,
        what: Quantity::ColorsOfManaSpentToCast,
    };
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, cost)
        .spell(vec![], opponent_loses(colors))
}

/// Lands that make either of two colors are tapped for one or the other,
/// whichever pays: with no mana left over it's the same (rule 601.2h),
/// unless a card counts the colors spent.
#[test]
fn which_types_of_mana_pay_matters_only_to_what_reads_them() {
    let with = |spell: CardDefinition| {
        Scenario::new()
            .battlefield(P0, &[STEAM_VENTS, STEAM_VENTS, STEAM_VENTS])
            .card_in_hand(P0, spell)
            .build()
    };
    let plain = |cost| {
        CardDefinition::sorcery(OracleId::new("test-plain"), "Plain", cost)
            .spell(vec![], opponent_loses(1))
    };
    assert_eq!(ways_to_cast(&with(plain("{2}"))), 1);
    assert_eq!(ways_to_cast(&with(plain("{1}{R}"))), 1);
    assert_eq!(ways_to_cast(&with(plain("{W}{R}"))), 0);
    // Two blue, two red, or one of each.
    assert_eq!(ways_to_cast(&with(converging("Converge", "{2}"))), 3);
}

/// Two of a land that taps for {C}, or for {R} and hurts: one can be tapped
/// for each, or both for {R}.
#[test]
fn like_lands_tapped_with_different_abilities() {
    let hurts = Effect::seq(vec![
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::Controller),
            amount: Amount::Fixed(1),
        },
    ]);
    let land = CardDefinition::land(OracleId::new("test-forge"), "Forge")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(vec![Cost::Tap], hurts));
    let spell = CardDefinition::sorcery(OracleId::new("test-plain"), "Plain", "{1}{R}")
        .spell(vec![], opponent_loses(1));
    let s = Scenario::new()
        .permanent(P0, land.clone())
        .permanent(P0, land)
        .card_in_hand(P0, spell)
        .build();
    assert_eq!(ways_to_cast(&s), 2);
}

/// Mana in the pool is one like another, whichever land made it, but for its
/// type.
#[test]
fn which_land_made_the_mana_in_the_pool_is_no_difference() {
    let floating = |spell: CardDefinition| {
        let mut s = Scenario::new()
            .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
            .card_in_hand(P0, spell)
            .build();
        for land in s.battlefield.clone() {
            let tap = GameAction::activate(P0, land, 0).build();
            s = apply(&s, tap, &ApplyFlags::NONE).unwrap();
        }
        s
    };
    let plain = CardDefinition::sorcery(OracleId::new("test-plain"), "Plain", "{2}")
        .spell(vec![], opponent_loses(1));
    let ways = ways_to_cast(&floating(plain));
    // The engine's own choice, and each of the three there are.
    assert!((3..=4).contains(&ways), "{ways}");
}

/// A land that takes mana to make mana pays with what it makes, whether the
/// mana it takes was floating or another land's; also when it makes no more
/// than it takes, so that more lands are tapped than the spell costs mana.
#[test]
fn a_land_that_takes_mana_pays_for_a_spell() {
    let wins = |takes: &str, floating: u32, islands: usize| {
        let filter = CardDefinition::land(OracleId::new("test-filter"), "Filter").with_ability(
            Ability::mana_ability(
                vec![Cost::Mana(ManaCost::parse(takes).unwrap()), Cost::Tap],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
            ),
        );
        let spell = CardDefinition::sorcery(OracleId::new("test-plain"), "Plain", "{R}")
            .spell(vec![], opponent_loses(1));
        let mut s = Scenario::new()
            .life(P1, 1)
            .battlefield(P0, &vec![ISLAND; islands])
            .permanent(P0, filter)
            .card_in_hand(P0, spell)
            .unknown_library(P1, 5)
            .build();
        s.players[0].mana_pool.add(ManaType::Green, floating);
        let report = Search::new(s, Options::default()).run();
        assert!(report.exhaustive, "{:?}", report.gaps);
        report.win
    };
    assert!(wins("{2}", 2, 0));
    assert!(wins("{1}", 0, 1));
    assert!(wins("{2}", 1, 1));
    assert!(!wins("{2}", 0, 1));
}

/// Which cards read the types or sources of mana spent.
#[test]
fn what_reads_the_mana_spent() {
    let reads =
        |ability: Ability| moves::reads_mana_spent(&body("Bank", 1, 1).with_ability(ability));
    let on_cast =
        |filter: EventFilter| Ability::triggered(Trigger::On(filter), vec![], opponent_loses(1));
    let cast = || EventFilter::cast(Who::You, ObjectFilter::spell());
    let from = EventPredicate::ManaSpentFrom(ObjectFilter::permanent().subtype("Treasure"));
    assert!(!reads(on_cast(cast())));
    assert!(reads(on_cast(cast().with(from))));
    let on_x = Quantity::ManaOfTypeSpentOnX(ManaType::Black);
    for (what, does) in [(on_x, true), (Quantity::ManaSpentToCast, false)] {
        let of = Objects::Triggering;
        let loses = opponent_loses(Amount::Quantity { of, what });
        let trigger = Ability::triggered(Trigger::On(cast()), vec![], loses);
        assert_eq!(reads(trigger), does);
    }
}

/// In whichever order mana of different types was made it's the same
/// position, also beside mana that stays as steps end.
#[test]
fn the_order_mana_was_made_in_is_no_difference() {
    use mtg_engine::mana::ManaUnit;
    let position = Position {
        canon: mtg_engine_solver::canon::Canon {
            mana_spent_lengths: true,
        },
        keep: Lookups::NONE,
    };
    let stays = ManaUnit {
        persistent: true,
        ..ManaUnit::plain(ManaType::Green)
    };
    let [red, blue] = [ManaType::Red, ManaType::Blue].map(ManaUnit::plain);
    let key = |units: [&ManaUnit; 3]| {
        let mut s = Scenario::new().build();
        s.players[0].mana_pool.units = units.into_iter().cloned().collect();
        position.key(&s)
    };
    let one = key([&red, &blue, &stays]);
    assert!(one == key([&blue, &red, &stays]));
    assert!(one != key([&red, &red, &stays]));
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
    in_both_orders(&s, keep)
}

/// The keys of the two orders of casting the two sorceries in hand, as in
/// `both_orders`.
fn in_both_orders(s: &GameState, keep: Lookups) -> [u128; 2] {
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

/// The keys of the two orders of dealing 1 damage to a creature and
/// destroying it, where `keep` was looked up.
fn how_it_died(keep: Lookups) -> [u128; 2] {
    let every = ObjectFilter::creature;
    let s = Scenario::new()
        .permanent(P1, body("Doomed", 2, 2))
        .card_in_hand(
            P0,
            free_sorcery(
                "Scorch Everyone",
                Effect::damage(1, DamageTo::Each(every())),
            ),
        )
        .card_in_hand(
            P0,
            free_sorcery("Sweep", Effect::Destroy(Objects::Matching(every()))),
        )
        .build();
    in_both_orders(&s, keep)
}

/// A creature that died damaged and one that died unharmed leave the same
/// position, until something looks at how it left (rule 608.2h), and not
/// only which creature the card in the graveyard was (rule 400.7).
#[test]
fn how_a_creature_left_is_no_difference_until_something_asks() {
    let which_it_was = Lookups {
        former_ids: true,
        ..Lookups::NONE
    };
    for asked in [Lookups::NONE, which_it_was] {
        let [damaged, unharmed] = how_it_died(asked);
        assert_eq!(damaged, unharmed);
    }
    let how_it_left = Lookups {
        as_they_left: true,
        ..Lookups::NONE
    };
    let [damaged, unharmed] = how_it_died(how_it_left);
    assert_ne!(damaged, unharmed);
}

/// A search notices when a card asks how what left this turn was as it
/// left, and tells apart the positions where the answer differs: the
/// creature has to die tapped, which nothing else in the position shows.
#[test]
fn how_a_creature_left_is_kept_when_asked() {
    let every = || Objects::Matching(ObjectFilter::creature());
    let died_tapped = EventFilter::dies(ObjectFilter::creature().tapped(true));
    let count = Amount::count_this_turn(died_tapped);
    let s = Scenario::new()
        .permanent(P1, body("Doomed", 2, 2))
        .card_in_hand(P0, free_sorcery("Tire", Effect::Tap(every())))
        .card_in_hand(P0, free_sorcery("Sweep", Effect::Destroy(every())))
        .card_in_hand(P0, free_sorcery("Count", opponent_loses(count)))
        .life(P1, 1)
        .build();
    let options = Options {
        check_merges: 1,
        ..Options::default()
    };
    let report = Search::new(s, options).run();
    assert!(report.win);
    assert!(report.exhaustive, "{:?}", report.gaps);
    assert!(report.kept.as_they_left);
    assert_eq!(report.merges.wrong, 0);
}

/// Before anything asks, a key says how a creature left once a spell on the
/// stack names the card it became; the key of the position before didn't,
/// which counts as asking.
#[test]
fn a_spell_that_names_what_left_brings_back_how_it_was() {
    let every = Objects::Matching(ObjectFilter::creature());
    let dead = ObjectFilter::card_in_graveyard().with_type(CardType::Creature);
    let bury = CardDefinition::sorcery(OracleId::new("test-bury"), "Bury", "{0}").spell(
        vec![TargetSpec::object(dead)],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P1, body("Doomed", 2, 2))
        .card_in_hand(P0, free_sorcery("Sweep", Effect::Destroy(every)))
        .card_in_hand(P0, bury)
        .card_in_hand(P0, free_sorcery("Gain", Effect::gain_life(1)))
        .build();
    let hand = s.player(P0).hand.clone();
    let flags = mtg_engine_solver::play::flags();
    let sweep = apply(&s, GameAction::cast(P0, hand[0]).build(), &flags).unwrap();
    let swept = apply(&sweep, GameAction::pass(P0), &flags).unwrap();
    let doomed = Target::Object(swept.player(P1).graveyard[0]);
    let position = Position {
        canon: Default::default(),
        keep: Lookups::NONE,
    };
    let (_, left_out) = position.key_and_left_out(&swept);
    let watch = position.watch(&swept, left_out);
    let brings_back = |cast: GameAction| {
        let next = apply(&swept, cast, &flags).unwrap();
        position.key_and_left_out(&next).1.brings_back(&watch)
    };
    assert!(brings_back(
        GameAction::cast(P0, hand[1]).targets(vec![doomed]).build()
    ));
    assert!(!brings_back(GameAction::cast(P0, hand[2]).build()));
}

/// What the next turn begins with (untapping, rule 502.3) asks nothing of
/// the turn that ended.
#[test]
fn the_next_turn_asks_nothing_of_this_one() {
    let s = Scenario::new()
        .permanent_tapped(P0, body("Mine", 1, 1))
        .permanent_tapped(P1, body("Theirs", 1, 1))
        .card_in_hand(P0, free_sorcery("One", Effect::seq(vec![])))
        .card_in_hand(P0, free_sorcery("Two", Effect::seq(vec![])))
        .build();
    let options = Options {
        check_merges: 1,
        ..Options::default()
    };
    let report = Search::new(s, options).run();
    assert!(report.exhaustive, "{:?}", report.gaps);
    assert_eq!(report.kept.ordered, Kinds::NONE);
    assert_eq!(report.merges.wrong, 0);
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

/// After an attack that isn't enough, what's left can be cast in the combat
/// damage step as well as at the end of combat: the latter is passed over.
#[test]
fn the_end_of_combat_is_like_the_damage_step() {
    for life in [4, 5] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, body("Attacker", 2, 2))
            .card_in_hand(P0, free_instant("Bolt", opponent_loses(1)))
            .card_in_hand(P0, free_sorcery("Drain", opponent_loses(1)))
            .life(P1, life)
            .build();
        let [all, few] = both_ways(&s);
        assert_eq!(few.win, life == 4);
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
    for step in [Step::BeginningOfCombat, Step::EndOfCombat, Step::End] {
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
            .permanent(P0, body("Attacker", 0, 1))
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
            .permanent(P0, body("Attacker", 0, 1))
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

/// Rule 601.2f: a spell's cost is known before its targets are. When the mana
/// there is has the wrong types for it, its targets, however many ways there
/// are to choose them, aren't gone through.
#[test]
fn rule_601_2f_mana_of_the_wrong_types_needs_no_targets() {
    let call = |crowd: usize| {
        let call = CardDefinition::instant(OracleId::new("test-call"), "Call", "{1}{U}{U}").spell(
            vec![TargetSpec::creature().any_number()],
            Effect::gain_life(1),
        );
        let mut s = Scenario::new()
            .card_in_hand(P0, call)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Blue, 1);
        for _ in 0..crowd {
            s = s.permanent(P1, body("A", 1, 1));
        }
        s
    };
    let casts = |s: &GameState| {
        let cast = |a: &&GameAction| matches!(a, GameAction::CastSpell { .. });
        all_tried(s).iter().filter(cast).count()
    };
    // (`all_tried` would be told of the sets left out.)
    assert_eq!(casts(&call(32).build()), 0);
    // An Island is the blue mana it lacks.
    assert_eq!(casts(&call(2).battlefield(P0, &[ISLAND]).build()), 4);
    // Rule 609.4b: mana that may be spent as though it were blue is enough.
    let any = CardDefinition::artifact(OracleId::new("test-lens"), "Lens", "{0}").with_ability(
        Ability::Static(StaticAbility::spend_mana_as_though(None, None)),
    );
    // There's no more than that, so no choice of which to spend.
    assert_eq!(casts(&call(2).permanent(P0, any).build()), 4);
}

/// Several threads that share a search find the wins that one does, and are
/// done when all is searched.
#[test]
fn threads_share_a_search() {
    let position = |life: i32| {
        let mut s = Scenario::new()
            .permanent(P0, body("First", 2, 2))
            .permanent(P0, body("Second", 1, 1))
            .permanent(P1, body("Wall", 0, 4))
            .life(P1, life);
        for (name, n) in [("One", 1), ("Two", 2), ("Three", 3)] {
            s = s.card_in_hand(P0, free_sorcery(name, opponent_loses(n)));
        }
        s.build()
    };
    // The wall stops one of the attackers.
    for life in [7, 8] {
        let searched = |threads: usize, hunters: bool| {
            let options = Options {
                threads,
                hunters,
                ..Options::default()
            };
            let r = Search::new(position(life), options).run();
            assert!(r.exhaustive, "{:?}", r.gaps);
            let mut wins: Vec<_> = r.signatures.into_iter().map(|(cards, _)| cards).collect();
            wins.sort();
            (r.win, r.winning_paths, wins)
        };
        let alone = searched(1, false);
        assert_eq!(alone.0, life == 7);
        for _ in 0..5 {
            assert_eq!(searched(4, false), alone);
        }
        assert_eq!(searched(4, true).0, alone.0);
    }
}

/// A win the exhaustive search comes to last (every spell here only helps the
/// opponent, so the one thing to do is to attack at once) is found sooner by
/// a hunt, alone or in turns with the search.
#[test]
fn a_hunt_finds_a_win_far_from_the_first_lines() {
    let mut s = Scenario::new()
        .permanent(P0, body("Attacker", 1, 1))
        .life(P1, 1);
    for i in 0..3 {
        let gains = Effect::GainLife {
            player: PlayerRef::EachOpponent,
            amount: 1.into(),
        };
        s = s.card_in_hand(P0, free_sorcery(&format!("Gift {i}"), gains));
    }
    let s = s.build();
    let searched = |hunters: bool, only_hunt: bool, seed: u64| {
        let options = Options {
            first_win: true,
            max_nodes: 100,
            time_limit: std::time::Duration::from_secs(600),
            hunters,
            only_hunt,
            seed,
            ..Options::default()
        };
        Search::new(s.clone(), options).run()
    };
    assert!(!searched(false, false, 0).win);
    for only_hunt in [true, false] {
        let won = |seed: &u64| searched(true, only_hunt, *seed).win;
        let seed = (0..10).find(won).expect("a win");
        let found = searched(true, only_hunt, seed);
        // The same seed plays the same games.
        assert!(found.win && !found.exhaustive, "seed {seed}");
        let [(cards, _)] = &found.signatures[..] else {
            panic!("{:?}", found.signatures);
        };
        assert_eq!(cards.len(), 1, "{cards:?}");
    }
}

/// Rule 509.1b: only blocks that could be made count toward the most the
/// opponent compares, so the one creature that can block the attacker does,
/// however many beside it can't.
#[test]
fn the_opponent_blocks_with_the_only_creature_that_can() {
    let s = (0..14)
        .fold(Scenario::new(), |s, _| {
            s.permanent(P1, body("walker", 1, 1))
        })
        .permanent(P1, body("archer", 1, 3).with_keywords(&[Keyword::Reach]))
        .permanent(P0, body("flyer", 2, 1).with_keywords(&[Keyword::Flying]))
        .step(Step::DeclareAttackers)
        .build();
    assert_eq!(opponent_blocks(&s), None, "nothing asks for blocks");
    let (flyer, archer) = (named(&s, P0, "flyer"), named(&s, P1, "archer"));
    let s = attack(&s, P0, &[flyer], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = BlockDeclaration {
        blocker: archer,
        attacker: flyer,
    };
    assert_eq!(opponent_blocks(&s), Some(vec![block]));
}

/// A caller that goes through the positions itself, and starts over as the
/// keys turn out to leave out something, meets each position once and finds
/// what the search does. How many it met, whether one is won, and how often
/// it started over.
fn gone_through(s: &GameState) -> (usize, bool, usize) {
    let mut search = Search::new(s.clone(), Options::default());
    for widened in 0.. {
        Lookups::begin();
        let mut met = BTreeSet::from([search.key(s)]);
        let (mut next, mut won) = (vec![s.clone()], false);
        while let Some(s) = next.pop()
            && !search.fell_short()
        {
            for (_, state, key) in search.follow(&s, || search.successors(&s)) {
                match outcome(&s, &state) {
                    Outcome::Playing if met.insert(key) => next.push(state),
                    Outcome::Won => won = true,
                    _ => {}
                }
            }
        }
        if !search.fell_short() {
            return (met.len(), won, widened);
        }
        search.widen();
    }
    unreachable!()
}

#[test]
fn a_caller_can_go_through_the_positions_itself() {
    let hand = |last: Effect| {
        ["One", "Two"]
            .iter()
            .fold(Scenario::new().life(P1, 3), |s, name| {
                s.card_in_hand(P0, free_sorcery(name, Effect::seq(vec![])))
            })
            .card_in_hand(P0, free_sorcery("Last", last))
            .build()
    };
    let (plain, won, before) = gone_through(&hand(opponent_loses(2)));
    assert!(!won);
    // The positions where one, both or neither of the others was cast before
    // are kept apart only when a card counts them.
    let count = Amount::spells_cast_this_turn(ObjectFilter::spell());
    let (counted, won, widened) = gone_through(&hand(opponent_loses(count)));
    assert!(won);
    assert!(widened > before);
    assert!(counted > plain);
}

/// Rules 702.37e / 118.3: a permanent is turned face up by giving up what
/// its morph cost names, whichever way that can be done.
#[test]
fn rule_702_37e_a_morph_cost_that_isnt_mana_is_tried_every_way() {
    let raider = body("raider", 3, 1).with_ability(Ability::morph_with(vec![Cost::DiscardCard]));
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .card_in_hand(P0, raider)
        .hand(P0, &[GIANT_GROWTH, LIGHTNING_BOLT])
        .build();
    let (s, _) = play_face_down(&s, P0, &OracleId::new("test-raider"));
    let mut gaps = Gaps::default();
    let tried = moves::moves(&s, &moves::Context::of(&s), &mut gaps);
    assert!(gaps.is_empty(), "{gaps:?}");
    let turned = |m: &&moves::Move| matches!(m.action, GameAction::TurnFaceUp { .. });
    assert_eq!(tried.iter().filter(turned).count(), 2, "either card");
}

/// The moves tried in `s`, which leave nothing out.
fn all_tried(s: &GameState) -> Vec<GameAction> {
    let mut gaps = Gaps::default();
    let tried = moves::moves(s, &moves::Context::of(s), &mut gaps);
    assert!(gaps.is_empty(), "{gaps:?}");
    tried.into_iter().map(|m| m.action).collect()
}

/// Rule 602.1b: an ability of a permanent the opponent controls is tried
/// when its text lets the player activate it, and only then.
#[test]
fn rule_602_1b_abilities_the_opponents_permanents_offer_are_tried() {
    let by = |name: &str, activator| {
        body(name, 1, 1).with_ability(
            Ability::activated(vec![Cost::PayLife(1)], vec![], Effect::gain_life(1))
                .activated_by(activator),
        )
    };
    let s = Scenario::new()
        .permanent(P1, by("anyone", Activator::AnyPlayer))
        .permanent(P1, by("opponents", Activator::Opponents))
        .permanent(P1, by("controller", Activator::Controller))
        .permanent(P0, by("not you", Activator::Opponents))
        .build();
    let mut activated: Vec<ObjectId> = all_tried(&s)
        .iter()
        .filter_map(|a| match a {
            GameAction::ActivateAbility { source, .. } => Some(*source),
            _ => None,
        })
        .collect();
    activated.sort();
    assert_eq!(activated, ["anyone", "opponents"].map(|n| named(&s, P1, n)),);
}

/// Rule 601.3: cards an effect lets the player cast from the opponent's hand.
#[test]
fn rule_601_3_casting_from_the_opponents_hand_is_tried() {
    let may_play = CardDefinition::enchantment(OracleId::new("test-may-play"), "May Play", "{0}")
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }));
    let revealed = CardDefinition::enchantment(OracleId::new("test-open"), "Open Hand", "{0}")
        .with_ability(Ability::Static(StaticAbility::PlayWithHandRevealed));
    let s = Scenario::new()
        .permanent(P0, may_play)
        .permanent(P1, revealed)
        .mana(P0, ManaType::Red, 1)
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .build();
    let [bolt, forest] = s.player(P1).hand[..] else {
        panic!()
    };
    let tried = all_tried(&s);
    let casts = |a: &&GameAction| matches!(a, GameAction::CastSpell { card, .. } if *card == CardToPlay::Object(bolt));
    let plays = |a: &&GameAction| matches!(a, GameAction::PlayLand { card, .. } if *card == CardToPlay::Object(forest));
    assert_eq!(tried.iter().filter(casts).count(), 2, "at either player");
    assert_eq!(tried.iter().filter(plays).count(), 1);
}

/// Rule 702.170f: plotting the top card of the library.
#[test]
fn rule_702_170f_plotting_from_the_library_is_tried() {
    let top = || ObjectFilter::card_in_library().you_own().top_of_library();
    let plots = CardDefinition::enchantment(OracleId::new("test-plots"), "Plots", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: top(),
            ability: Box::new(Ability::plot_for_mana_cost()),
        }))
        .with_ability(Ability::Static(StaticAbility::MayPlot { cards: top() }));
    let s = Scenario::new()
        .permanent(P0, plots)
        .library(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let plotted: Vec<ObjectId> = all_tried(&s)
        .iter()
        .filter_map(|a| match a {
            GameAction::Plot { card, .. } => Some(*card),
            _ => None,
        })
        .collect();
    assert_eq!(plotted, [s.player(P0).library[0]]);
}

/// Rule 107.4e: {2/W} is paid with one white mana or two of any kind, and
/// every way there is to is tried, however many lands it takes.
#[test]
fn rule_107_4e_a_monocolored_hybrid_cost_is_paid_every_way() {
    let hybrid = || {
        CardDefinition::sorcery(OracleId::new("test-hybrid"), "Hybrid", "{2/W}{2/W}")
            .spell(vec![], opponent_loses(1))
    };
    let with = |plains: usize, islands: usize| {
        Scenario::new()
            .battlefield(P0, &vec![PLAINS; plains])
            .battlefield(P0, &vec![ISLAND; islands])
            .card_in_hand(P0, hybrid())
            .build()
    };
    // Two white; one and two blue; four blue.
    assert_eq!(ways_to_cast(&with(2, 0)), 1);
    assert_eq!(ways_to_cast(&with(1, 2)), 1);
    assert_eq!(ways_to_cast(&with(0, 4)), 1);
    assert_eq!(ways_to_cast(&with(2, 4)), 3);
    assert_eq!(ways_to_cast(&with(1, 1)), 0);
    // The same of the mana in the pool.
    let mut s = Scenario::new().card_in_hand(P0, hybrid()).build();
    s.players[0].mana_pool.add(ManaType::White, 1);
    s.players[0].mana_pool.add(ManaType::Blue, 3);
    let left: BTreeSet<(u32, u32)> =
        moves::moves(&s, &moves::Context::of(&s), &mut Gaps::default())
            .into_iter()
            .filter(|m| matches!(m.action, GameAction::CastSpell { .. }))
            .map(|m| {
                let s = apply(&s, m.action, &ApplyFlags::NONE).unwrap();
                let pool = &s.player(P0).mana_pool;
                (pool.get(ManaType::White), pool.get(ManaType::Blue))
            })
            .collect();
    // The white for one of them, or as any mana with a blue.
    assert_eq!(left, BTreeSet::from([(0, 0), (0, 1)]));
}

/// The activations tried of `name`, each by what it names for its cost.
fn activated_naming(s: &GameState, player: PlayerId, name: &str) -> Vec<Vec<AdditionalCost>> {
    let id = named(s, player, name);
    all_tried(s)
        .into_iter()
        .filter_map(|a| match a {
            GameAction::ActivateAbility {
                source, payment, ..
            } if source == id => Some(payment.additional),
            _ => None,
        })
        .collect()
}

/// Rule 118.3: a cost that returns several permanents names each of them.
#[test]
fn rule_118_3_a_cost_that_returns_two_lands_is_paid_every_way() {
    let land = ObjectFilter::permanent()
        .with_type(CardType::Land)
        .you_control();
    let returns = body("returns", 1, 1).with_ability(Ability::activated(
        vec![Cost::ReturnMatching {
            filter: land,
            count: 2,
        }],
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .permanent(P0, returns)
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP])
        .build();
    let tried = activated_naming(&s, P0, "returns");
    assert_eq!(tried.len(), 3);
    assert!(tried.iter().all(|named| named.len() == 2), "{tried:?}");
}

/// Five of nine Treasures are any five: of the ways to pay a cost that only
/// differ in which of several equal permanents they name, one is tried, and it
/// leaves those that pay the mana.
#[test]
fn which_of_equal_permanents_a_cost_takes_is_no_difference() {
    let artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    let takes = |name: &str, count: i32, mana: &str| {
        let mut costs = vec![Cost::sacrifice_permanents(artifact(), count, vec![])];
        if !mana.is_empty() {
            costs.push(Cost::Mana(ManaCost::parse(mana).unwrap()));
        }
        body(name, 1, 1).with_ability(Ability::activated(costs, vec![], Effect::gain_life(1)))
    };
    let treasure = || crate::cards::token(&crate::cards::token_ids::TREASURE).unwrap();
    let nine = (0..9).fold(Scenario::new(), |s, _| s.permanent(P0, treasure()));
    let s = nine
        .permanent(P0, takes("five", 5, ""))
        .battlefield(P0, &[SOL_RING])
        .build();
    // Five Treasures, or four and the other artifact.
    assert_eq!(activated_naming(&s, P0, "five").len(), 2);

    // The same as five costs, and with too few of them.
    let one = || Cost::sacrifice_permanents(artifact(), 1, vec![]);
    let apart = body("apart", 1, 1).with_ability(Ability::activated(
        vec![one(), one(), one(), one(), one()],
        vec![],
        Effect::gain_life(1),
    ));
    let with = |treasures: usize| {
        (0..treasures)
            .fold(Scenario::new(), |s, _| s.permanent(P0, treasure()))
            .permanent(P0, apart.clone())
            .battlefield(P0, &[SOL_RING])
            .build()
    };
    assert_eq!(activated_naming(&with(9), P0, "apart").len(), 2);
    assert_eq!(activated_naming(&with(4), P0, "apart").len(), 1);
    assert!(activated_naming(&with(3), P0, "apart").is_empty());

    let three = (0..3).fold(Scenario::new(), |s, _| s.permanent(P0, treasure()));
    let s = three.permanent(P0, takes("two", 2, "{1}")).build();
    assert!(!activated_naming(&s, P0, "two").is_empty());
}

/// Rule 602.2a: whoever activates an ability pays its costs, with what's
/// theirs, also when the permanent is the opponent's.
#[test]
fn rule_602_2a_the_opponents_permanents_ability_is_paid_with_your_things() {
    let discards = body("discards", 1, 1).with_ability(
        Ability::activated(vec![Cost::DiscardCard], vec![], Effect::gain_life(1))
            .activated_by(Activator::AnyPlayer),
    );
    let s = Scenario::new()
        .permanent(P1, discards)
        .hand(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let mut tried = activated_naming(&s, P1, "discards");
    tried.sort_by_key(|named| format!("{named:?}"));
    let hand = &s.player(P0).hand;
    let each = hand.iter().map(|card| vec![AdditionalCost::Discard(*card)]);
    assert_eq!(tried, each.collect::<Vec<_>>());
}

/// Rule 601.2b: "you may sacrifice any number of creatures": none is a number.
#[test]
fn rule_601_2b_sacrificing_any_number_may_be_none() {
    let spell = CardDefinition::sorcery(OracleId::new("test-greed"), "Greed", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            ObjectFilter::creature().you_control(),
            0,
        )))
        .spell(vec![], opponent_loses(1));
    let with = |bears: usize| {
        Scenario::new()
            .battlefield(P0, &vec![BEAR_CUB; bears])
            .card_in_hand(P0, spell.clone())
            .build()
    };
    assert_eq!(ways_to_cast(&with(0)), 1);
    assert_eq!(ways_to_cast(&with(2)), 4);
}

/// The modes and the costs named of each cast tried in `s`, once each.
fn modes_tried(s: &GameState) -> BTreeSet<(Vec<usize>, usize)> {
    all_tried(s)
        .into_iter()
        .filter_map(|a| match a {
            GameAction::CastSpell {
                mode,
                modes,
                payment,
                ..
            } => {
                let modes = mode.map_or(modes, |mode| vec![mode]);
                Some((modes, payment.additional.len()))
            }
            _ => None,
        })
        .collect()
}

fn choosing(name: &str, modes: Vec<(Vec<TargetSpec>, Effect)>) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}").modal(modes)
}

fn gains(life: i32) -> (Vec<TargetSpec>, Effect) {
    (vec![], Effect::gain_life(life))
}

/// Rule 702.42a: a spell with entwine may be cast with every mode, for the
/// entwine cost.
#[test]
fn rule_702_42a_a_spell_is_tried_entwined() {
    let with = |entwine: Ability| {
        Scenario::new()
            .battlefield(P0, &[FOREST, FOREST])
            .card_in_hand(
                P0,
                choosing("Entwined", vec![gains(1), gains(2), gains(3)]).with_ability(entwine),
            )
            .build()
    };
    let singles = [(vec![0], 0), (vec![1], 0), (vec![2], 0)];
    let all = |named: usize| singles.iter().cloned().chain([(vec![0, 1, 2], named)]);
    assert_eq!(
        modes_tried(&with(Ability::entwine("{2}"))),
        all(0).collect()
    );
    assert_eq!(
        modes_tried(&with(Ability::entwine("{3}"))),
        singles.iter().cloned().collect(),
        "too much mana"
    );
    let land = ObjectFilter::permanent().with_type(CardType::Land);
    let lands = Ability::entwine_with(vec![Cost::sacrifice_permanents(land, 2, vec![])]);
    assert_eq!(modes_tried(&with(lands)), all(2).collect());
}

/// Rule 702.120a: an escalate cost is paid for each mode beyond the first.
#[test]
fn rule_702_120a_escalate_costs_are_paid_for_each_mode_beyond_the_first() {
    let with = |hand: &[OracleId]| {
        let spell = CardDefinition::sorcery(OracleId::new("test-escalated"), "Escalated", "{0}")
            .modal_choose(3, false, vec![gains(1), gains(2), gains(3)])
            .choosing_at_least(1)
            .escalate_with(vec![Cost::DiscardCard]);
        Scenario::new()
            .card_in_hand(P0, spell)
            .hand(P0, hand)
            .build()
    };
    let one = [(vec![0], 0), (vec![1], 0), (vec![2], 0)];
    let two = [(vec![0, 1], 1), (vec![0, 2], 1), (vec![1, 2], 1)];
    let tried = |hand: &[OracleId]| modes_tried(&with(hand));
    let named = |modes: &[&[(Vec<usize>, usize)]]| modes.concat().into_iter().collect();
    assert_eq!(tried(&[]), named(&[&one]));
    assert_eq!(tried(&[SERRA_ANGEL]), named(&[&one, &two]));
    assert_eq!(
        tried(&[SERRA_ANGEL, SERRA_ANGEL]),
        named(&[&one, &two, &[(vec![0, 1, 2], 2)]])
    );
}

/// Rule 702.37c: cast face down it's a creature spell with no targets, also
/// when the card is an Aura.
#[test]
fn rule_702_37c_an_aura_cast_face_down_has_no_target() {
    let aura = CardDefinition::aura(
        OracleId::new("test-aura"),
        "Aura",
        "{4}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::morph("{1}"));
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, aura)
        .build();
    let casts: Vec<Vec<Target>> = all_tried(&s)
        .into_iter()
        .filter_map(|a| match a {
            GameAction::CastSpell { targets, .. } => Some(targets),
            _ => None,
        })
        .collect();
    assert_eq!(casts, [vec![]]);
}

/// Rule 118.8b: an additional cost a spell's caster may pay can be mana.
#[test]
fn rule_118_8b_an_optional_cost_of_mana_is_paid_too() {
    let spell = CardDefinition::instant(OracleId::new("test-optional"), "Optional", "{G}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::Mana(
            ManaCost::parse("{2}{R}").unwrap(),
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .card_in_hand(P0, spell)
        .build();
    assert_eq!(
        modes_tried(&s),
        [(vec![], 0), (vec![], 1)].into_iter().collect()
    );
}

/// A choice with millions of answers (ten cards put on the bottom "in any
/// order") gives the first ones, without making the others.
#[test]
fn a_choice_with_millions_of_answers_gives_the_first_ones() {
    let bottom = CardDefinition::instant(OracleId::new("test-bottom"), "Bottom", "{0}").spell(
        vec![],
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Hand).you_own()),
            position: LibraryPosition::BottomInAnyOrder,
        },
    );
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB; 10])
        .card_in_hand(P0, bottom)
        .build();
    let id = *s.player(P0).hand.last().unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
    let mut gaps = Gaps::default();
    let tried = moves::moves(&s, &moves::Context::of(&s), &mut gaps);
    assert_eq!(tried.len(), 20_000);
    assert!(!gaps.is_empty(), "not all of them, and it says so");
}
