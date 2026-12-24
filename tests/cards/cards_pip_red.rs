//! Behaviour tests for the red Fallout (PIP) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn energy(s: &GameState, p: PlayerId) -> u32 {
    s.player(p).counter(&CounterKind::energy())
}

fn rad(s: &GameState, p: PlayerId) -> u32 {
    s.player(p).counter(&CounterKind::rad())
}

fn with_counters(s: &GameState, p: PlayerId, kind: CounterKind, n: u32) -> GameState {
    let mut s = s.clone();
    s.player_mut(p).set_counter(kind, n);
    s
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The tokens of this name `p` controls.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.card.name.starts_with(name)
        })
        .collect()
}

/// A {0} instant dealing `n` damage to any target.
fn zap(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{0}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(n, 0))
}

fn cast_zap(s: &GameState, p: PlayerId, target: Target) -> GameState {
    let zap = s.find_in_hand_named(p, "Zap").unwrap();
    cast_from(s, p, zap, vec![target], Payment::default()).unwrap()
}

/// P0 attacks P1 with `attackers` in a position starting as attackers are
/// declared.
fn attack_with(s: &GameState, attackers: &[&OracleId]) -> GameState {
    let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(s, P0, c)).collect();
    attack(s, P0, &ids, P1)
}

/// The state with the next coin coming up heads (a win) or tails.
fn with_coin(s: &GameState, heads: bool) -> GameState {
    let mut s = s.clone();
    s.rng = (0..1000)
        .map(mtg_engine::rng::Rng::new)
        .find(|r| (r.clone().below(2) == 0) == heads)
        .unwrap();
    s
}

/// `p` gets a {0} instant with this effect, casts it, and it resolves
/// (what was on the stack waits below).
fn happens(s: &GameState, p: PlayerId, effect: Effect) -> GameState {
    let now =
        CardDefinition::instant(OracleId::new("test-now"), "Now", "{0}").spell(vec![], effect);
    let s = Scenario::new().card_in_hand(p, now).add_to(s);
    let card = s.find_in_hand_named(p, "Now").unwrap();
    resolve_top(&cast_from(&s, p, card, vec![], Payment::default()).unwrap())
}

fn all(filter: ObjectFilter) -> Objects {
    Objects::Matching(filter)
}

fn squad(times: u32, more: Vec<AdditionalCost>) -> Payment {
    let mut p = Payment::from_pool();
    p.additional
        .push(AdditionalCost::Repeatable { instance: 0, times });
    p.additional.extend(more);
    p
}

// ----- Cards ---------------------------------------------------------------

/// Assaultron Dominator: energy as it enters; each attacking artifact
/// creature you control may be paid for once, with a counter of your choice.
#[test]
fn assaultron_dominator_pays_energy_for_a_counter_of_your_choice() {
    let (s, _) = cast_creature(&ASSAULTRON_DOMINATOR, "{1}{R}");
    assert_eq!(energy(&s, P0), 2);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASSAULTRON_DOMINATOR, ORNITHOPTER, GRIZZLY_BEARS])
        .build();
    let s = with_counters(&s, P0, CounterKind::energy(), 2);
    let (dominator, thopter) = (bf(&s, P0, &ASSAULTRON_DOMINATOR), bf(&s, P0, &ORNITHOPTER));
    let s = attack_with(&s, &[&ASSAULTRON_DOMINATOR, &ORNITHOPTER, &GRIZZLY_BEARS]);
    assert_eq!(s.stack.len(), 2, "not for the Bears");
    // Each: 0 pays, then which counter.
    let after = |s: &GameState, which: usize| {
        let s = option(&resolve_top(s), P0, 0);
        option(&s, P0, which)
    };
    let one = after(&s, 0);
    assert_eq!(energy(&one, P0), 1);
    assert_eq!(plus_ones(&one, dominator) + plus_ones(&one, thopter), 1);
    let both = after(&one, 2);
    assert_eq!(energy(&both, P0), 0);
    let trample = [dominator, thopter]
        .into_iter()
        .filter(|id| both.has_keyword(*id, Keyword::Trample))
        .count();
    assert_eq!(trample, 1);
    let first = after(&s, 1);
    assert!(
        first.has_keyword(dominator, Keyword::FirstStrike)
            || first.has_keyword(thopter, Keyword::FirstStrike)
    );
    // Declined: nothing paid, no counter.
    let no = option(&resolve_top(&s), P0, 1);
    assert_eq!(energy(&no, P0), 2);
    assert_eq!(plus_ones(&no, dominator) + plus_ones(&no, thopter), 0);
}

/// Bottle-Cap Blast: a tapped Treasure for each excess damage to a
/// permanent (damage already marked counts); none for a player; improvise.
#[test]
fn bottle_cap_blast_makes_treasures_of_the_excess() {
    let s = Scenario::new()
        .hand(P0, &[BOTTLE_CAP_BLAST])
        .battlefield(P0, &[ORNITHOPTER, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let blast = |s: &GameState, t: Target| {
        settle(&cast(
            s,
            P0,
            &BOTTLE_CAP_BLAST,
            vec![t],
            Payment::from_pool(),
        ))
    };
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let g = blast(&s, bears);
    let made = tokens(&g, P0, "Treasure");
    assert_eq!(made.len(), 3);
    assert!(made.iter().all(|t| g.object(*t).unwrap().tapped));
    assert!(tokens(&blast(&s, Target::Player(P1)), P0, "Treasure").is_empty());
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    assert_eq!(tokens(&blast(&s, angel), P0, "Treasure").len(), 1);
    // Improvise: the artifact pays for {1}.
    let s = Scenario::new()
        .hand(P0, &[BOTTLE_CAP_BLAST])
        .battlefield(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let improvised = Payment {
        additional: vec![AdditionalCost::Improvise(vec![thopter])],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &BOTTLE_CAP_BLAST,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &BOTTLE_CAP_BLAST,
        vec![Target::Player(P1)],
        improvised,
    );
    assert_eq!(settle(&s).player(P1).life, 15);
}

/// Crimson Caravaneer: a Junk token for each combat damage to a player (two
/// with double strike); the Junk token exiles the top card to be played this
/// turn, only as a sorcery.
#[test]
fn crimson_caravaneer_makes_junk_that_can_be_opened() {
    let s = Scenario::new()
        .battlefield(P0, &[CRIMSON_CARAVANEER])
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let s = settle(&hit_unblocked(&s, bf(&s, P0, &CRIMSON_CARAVANEER)));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert_eq!(s.player(P1).life, 18);
    let junk = tokens(&s, P0, "Junk");
    assert_eq!(junk.len(), 2);
    let i = ability_index(&s, junk[0], "Exile the top card");
    let s = settle(&activate(&s, P0, junk[0], i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens(&s, P0, "Junk").len(), 1);
    let land = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Duchess, Wayward Tavernkeep: a quest counter on each creature of yours
/// that hits a player; any permanent's quest counter pays for a Junk token.
#[test]
fn duchess_wayward_tavernkeep_trades_quest_counters_for_junk() {
    let quest = || CounterKind::Named("quest".into());
    let s = Scenario::new()
        .battlefield(P0, &[DUCHESS_WAYWARD_TAVERNKEEP, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(s.object(bears).unwrap().counter(&quest()), 1);
    let s = Scenario::new()
        .battlefield(P0, &[DUCHESS_WAYWARD_TAVERNKEEP, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &SOL_RING, quest(), 1)
        .counters(P1, &GRIZZLY_BEARS, quest(), 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let duchess = bf(&s, P0, &DUCHESS_WAYWARD_TAVERNKEEP);
    let i = ability_index(&s, duchess, "Remove a quest counter");
    let from = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(id, quest(), 1)])],
        ..Payment::from_pool()
    };
    let theirs = from(bf(&s, P1, &GRIZZLY_BEARS));
    assert!(activate(&s, P0, duchess, i, vec![], theirs).is_err());
    let ring = bf(&s, P0, &SOL_RING);
    let s = settle(&activate(&s, P0, duchess, i, vec![], from(ring)).unwrap());
    assert_eq!(tokens(&s, P0, "Junk").len(), 1);
    assert_eq!(s.object(ring).unwrap().counter(&quest()), 0);
    assert!(activate(&s, P0, duchess, i, vec![], from(ring)).is_err());
}

/// Grim Reaper's Sprint: {3} less once a creature died; your creatures
/// untap; cast in your main phase, another combat phase follows.
#[test]
fn grim_reapers_sprint_untaps_and_adds_a_combat() {
    let setup = |died: bool, mana: u32| {
        Scenario::new()
            .creature_died_this_turn(died)
            .hand(P0, &[GRIM_REAPERS_SPRINT])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let go = |s: &GameState| {
        let bears = Target::Object(bf(s, P0, &GRIZZLY_BEARS));
        try_cast(
            s,
            P0,
            &GRIM_REAPERS_SPRINT,
            vec![bears],
            Payment::from_pool(),
        )
    };
    assert!(go(&setup(false, 4)).is_err());
    assert!(go(&setup(true, 1)).is_err());
    assert!(go(&setup(false, 5)).is_ok());
    let s = settle(&go(&setup(true, 2)).unwrap());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let combats = |s: &GameState| {
        let mut n = 0;
        let mut s = s.clone();
        while s.turn.step != Step::End {
            if matches!(s.pending, Some(Decision::DeclareAttackers { .. })) {
                n += 1;
                s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
            }
            let now = s.turn.step;
            s = advance_until(&s, |s| {
                s.turn.step != now || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
            });
        }
        n
    };
    assert_eq!(combats(&s), 2);
    assert_eq!(combats(&setup(false, 0)), 1);
}

/// Grim Reaper's Sprint entering in a combat phase untaps, with no more
/// combat; it isn't your main phase in the opponent's turn either.
#[test]
fn grim_reapers_sprint_outside_your_main_phase_only_untaps() {
    let flash = CardDefinition::instant(OracleId::new("test-flash"), "Flash In", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard().subtype("Aura"),
        )),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GRIM_REAPERS_SPRINT])
        .card_in_hand(P0, flash)
        .build();
    let s = attack_with(&s, &[&GRIZZLY_BEARS]);
    let card = s.find_in_hand_named(P0, "Flash In").unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End || s.turn.step == Step::BeginningOfCombat
    });
    assert_eq!(s.turn.step, Step::End);
}

/// Ian the Reckless: triggers only while modified; its power to you and any
/// target, or nothing.
#[test]
fn ian_the_reckless_hurts_you_and_any_target_when_modified() {
    let setup = |counters: u32| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[IAN_THE_RECKLESS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &IAN_THE_RECKLESS, CounterKind::PlusOnePlusOne, counters)
            .card_in_hand(P0, zap(9))
            .build()
    };
    assert!(
        attack_with(&setup(0), &[&IAN_THE_RECKLESS])
            .stack
            .is_empty()
    );
    let s = attack_with(&setup(1), &[&IAN_THE_RECKLESS]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let asked = resolve_top(&s);
    let yes = option(&asked, P0, 1);
    assert_eq!(yes.player(P0).life, 17);
    assert!(yes.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let no = option(&asked, P0, 0);
    assert_eq!(no.player(P0).life, 20);
    assert_eq!(no.object(giant).unwrap().damage, 0);
    // Gone by then: modified as it last was, its last power.
    let ian = Target::Object(bf(&s, P0, &IAN_THE_RECKLESS));
    let gone = resolve_top(&cast_zap(&s, P0, ian));
    let gone = option(&resolve_top(&gone), P0, 1);
    assert_eq!(gone.player(P0).life, 17);
    // No longer modified: it doesn't resolve.
    let mut s = s;
    let id = bf(&s, P0, &IAN_THE_RECKLESS);
    s.object_mut(id).unwrap().counters.clear();
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Junk Jet: a Junk token; sacrificing another artifact doubles the equipped
/// creature's power, each time what it is then; a power below 0 goes
/// further down.
#[test]
fn junk_jet_doubles_the_equipped_creatures_power() {
    let s = Scenario::new()
        .hand(P0, &[JUNK_JET])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(&s, P0, &JUNK_JET, vec![], Payment::from_pool()));
    assert_eq!(tokens(&s, P0, "Junk").len(), 1);
    let setup = |host: &OracleId| {
        Scenario::new()
            .battlefield(P0, &[host.clone(), SOL_RING, MILLSTONE])
            .attached(P0, &JUNK_JET, P0, host)
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let double = |s: &GameState, cost: &OracleId| {
        let cost = sacrificing(bf(s, P0, cost));
        let jet = bf(s, P0, &JUNK_JET);
        let i = ability_index(s, jet, "Double");
        activate(s, P0, jet, i, vec![], cost).map(|s| settle(&s))
    };
    let s = setup(&GRIZZLY_BEARS);
    assert!(double(&s, &JUNK_JET).is_err(), "another artifact");
    let s = double(&s, &SOL_RING).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
    let s = double(&s, &MILLSTONE).unwrap();
    assert_eq!(pt(&s, bears), (8, 2));
    // -1 becomes -2.
    let weak =
        CardDefinition::creature(OracleId::new("test-weak"), "Weak", "{0}", &["Wall"], -1, 4);
    let s = Scenario::new()
        .permanent(P0, weak)
        .battlefield(P0, &[SOL_RING, JUNK_JET])
        .mana(P0, ManaType::Red, 4)
        .build();
    let weak = s.find_on_battlefield_named(P0, "Weak").unwrap();
    let jet = bf(&s, P0, &JUNK_JET);
    let i = ability_index(&s, jet, "Equip");
    let one = Payment {
        pool: Some(vec![0]),
        ..Payment::default()
    };
    let s = settle(&activate(&s, P0, jet, i, vec![Target::Object(weak)], one).unwrap());
    let s = double(&s, &SOL_RING).unwrap();
    assert_eq!(pt(&s, weak), (-2, 4));
}

/// Megaton's Fate: destroy an artifact and get four Treasures, or 8 damage
/// to each creature and four rad counters for each player.
#[test]
fn megatons_fate_disarms_or_detonates() {
    let s = Scenario::new()
        .hand(P0, &[MEGATONS_FATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let pool = Payment::from_pool;
    let g = settle(&cast_mode(
        &s,
        P0,
        &MEGATONS_FATE,
        vec![ring],
        pool(),
        Some(0),
    ));
    assert!(g.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(tokens(&g, P0, "Treasure").len(), 4);
    assert_eq!((rad(&g, P0), rad(&g, P1)), (0, 0));
    let g = settle(&cast_mode(&s, P0, &MEGATONS_FATE, vec![], pool(), Some(1)));
    assert!(g.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(g.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!((rad(&g, P0), rad(&g, P1)), (4, 4));
    assert_eq!((g.player(P0).life, g.player(P1).life), (20, 20));
}

/// Mysterious Stranger: one instant or sorcery card from each graveyard
/// that has one; a random one of two may be cast as a copy; with only one
/// exiled there's no copy.
#[test]
fn mysterious_stranger_casts_a_copy_of_one_of_two() {
    let setup = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[MYSTERIOUS_STRANGER])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .mana(P0, ManaType::Red, 4)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &MYSTERIOUS_STRANGER,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = setup(&[LIGHTNING_BOLT, GRIZZLY_BEARS], &[SHOCK, FOREST]);
    let bolt = Target::Object(s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap());
    let shock = Target::Object(s.find_in_graveyard(P1, &SHOCK).unwrap());
    let bears = Target::Object(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let refused = |targets: Vec<Target>| {
        let answer = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&s, answer, &ApplyFlags::NONE).is_err()
    };
    assert!(refused(vec![bears, shock]));
    assert!(refused(vec![bolt, Target::Unchosen]), "not up to one");
    let mut lives = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let mut s = choose_targets(&s, P0, vec![bolt, shock]);
        s.rng = mtg_engine::rng::Rng::new(seed);
        let s = resolve_top(&s);
        let Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) = s.pending.clone()
        else {
            panic!("a copy to cast: {:?}", s.pending)
        };
        let done = settle(&cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap());
        lives.insert(done.player(P1).life);
        assert_eq!(exiled_owned_by(&done, P0).len(), 1);
        assert_eq!(exiled_owned_by(&done, P1).len(), 1);
        // Declined.
        let no = option(&s, P0, 0);
        assert!(no.stack.is_empty() && no.pending.is_none());
        assert_eq!(no.player(P1).life, 20);
    }
    assert_eq!(lives.into_iter().collect::<Vec<_>>(), vec![17, 18]);
    // One graveyard only: exiled, and nothing to copy.
    let s = setup(&[], &[SHOCK, FOREST]);
    let shock = Target::Object(s.find_in_graveyard(P1, &SHOCK).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Unchosen, shock]);
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = settle(&setup(&[GRIZZLY_BEARS], &[]));
    assert!(s.pending.is_none());
    assert!(s.exile.is_empty());
}

/// Powder Ganger: a token for each squad payment, and each of the creatures
/// destroys up to one artifact.
#[test]
fn powder_ganger_brings_a_squad_that_destroys_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[POWDER_GANGER])
        .battlefield(P1, &[SOL_RING, MILLSTONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let stone = Target::Object(bf(&s, P1, &MILLSTONE));
    let card = s.find_in_hand(P0, &POWDER_GANGER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], squad(1, vec![])).unwrap());
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![bears],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let mut s = choose_targets(&s, P0, vec![ring]);
    let mut asked = 1;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            asked += 1;
            choose_targets(&s, P0, vec![stone])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(asked, 2);
    assert_eq!(tokens(&s, P0, "Powder Ganger").len(), 1);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &MILLSTONE).is_none());
}

/// Rose, Cutthroat Raider: a Junk at end of combat if you attacked the
/// opponent (not only their planeswalker), and {R} for sacrificing one.
#[test]
fn rose_cutthroat_raider_raids_for_junk_and_mana() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROSE_CUTTHROAT_RAIDER, GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .library(P0, &[MOUNTAIN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let at_end = |s: &GameState| {
        settle(&advance_until(s, |s| {
            s.turn.step == Step::EndOfCombat && s.priority.is_some()
        }))
    };
    let none = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    let none = advance_until(&none, |s| s.turn.step == Step::PostcombatMain);
    assert!(tokens(&none, P0, "Junk").is_empty());
    let jace = s
        .permanents_controlled_by(P1)
        .into_iter()
        .next()
        .expect("the planeswalker");
    let walker = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(tokens(&at_end(&walker), P0, "Junk").is_empty());
    let s = at_end(&attack_with(&s, &[&GRIZZLY_BEARS]));
    let junk = tokens(&s, P0, "Junk");
    assert_eq!(junk.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let i = ability_index(&s, junk[0], "Exile the top card");
    let s = activate(&s, P0, junk[0], i, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "a triggered ability on the stack");
    let s = settle(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Synth Eradicator: the top card exiled, then energy or playing it; the
/// energy pays for 3 damage.
#[test]
fn synth_eradicator_takes_energy_or_the_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYNTH_ERADICATOR])
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let s = resolve_top(&attack_with(&s, &[&SYNTH_ERADICATOR]));
    let land = exiled(&s, &MOUNTAIN);
    let main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
        })
    };
    let play = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
    };
    let took = main(&option(&s, P0, 0));
    assert_eq!(energy(&took, P0), 2);
    assert!(play(&took).is_err());
    let kept = main(&option(&s, P0, 1));
    assert_eq!(energy(&kept, P0), 0);
    assert!(play(&kept).is_ok());
    let s = Scenario::new().battlefield(P0, &[SYNTH_ERADICATOR]).build();
    let shoot = |s: &GameState| {
        use_ability(
            s,
            P0,
            &SYNTH_ERADICATOR,
            "3 damage",
            vec![Target::Player(P1)],
        )
    };
    let two = with_counters(&s, P0, CounterKind::energy(), 2);
    assert!(shoot(&two).is_err());
    let s = with_counters(&s, P0, CounterKind::energy(), 4);
    let s = settle(&shoot(&s).unwrap());
    assert_eq!((energy(&s, P0), s.player(P1).life), (1, 17));
}

/// The Motherlode, Excavator: energy for the opponent's nonbasic lands, as
/// the ability resolves.
#[test]
fn the_motherlode_excavator_counts_their_nonbasic_lands() {
    let s = Scenario::new()
        .hand(P0, &[THE_MOTHERLODE_EXCAVATOR])
        .battlefield(P0, &[STRIP_MINE])
        .battlefield(P1, &[STRIP_MINE, MISHRAS_FACTORY, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &THE_MOTHERLODE_EXCAVATOR,
        vec![],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(energy(&settle(&s), P0), 2);
}

/// The Motherlode, Excavator attacking: {E}{E}{E}{E} destroys a nonbasic
/// land and keeps their creatures without flying, later arrivals too, from
/// blocking; without its target, neither.
#[test]
fn the_motherlode_excavator_digs_up_a_land_as_it_attacks() {
    let bear = || {
        CardDefinition::creature(
            OracleId::new("test-late"),
            "Latecomer",
            "{0}",
            &["Bear"],
            2,
            2,
        )
        .with_keywords(&[Keyword::Flash])
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_MOTHERLODE_EXCAVATOR])
        .battlefield(P1, &[STRIP_MINE, FOREST, HILL_GIANT, AIR_ELEMENTAL])
        .card_in_hand(P1, bear())
        .build();
    let s = with_counters(&s, P0, CounterKind::energy(), 4);
    let lode = bf(&s, P0, &THE_MOTHERLODE_EXCAVATOR);
    let s = resolve_top(&attack_with(&s, &[&THE_MOTHERLODE_EXCAVATOR]));
    let no = option(&s, P0, 1);
    assert_eq!(energy(&no, P0), 4);
    assert!(no.stack.is_empty() && no.pending.is_none());
    let paid = option(&s, P0, 0);
    assert_eq!(energy(&paid, P0), 0);
    let mine = Target::Object(bf(&paid, P1, &STRIP_MINE));
    let forest = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&paid, P1, &FOREST))],
    };
    let paid = if paid.pending.is_some() {
        assert!(apply(&paid, forest, &ApplyFlags::NONE).is_err());
        choose_targets(&paid, P0, vec![mine])
    } else {
        paid
    };
    let blocks = |s: &GameState, b: &str| {
        let id = s.find_on_battlefield_named(P1, b).unwrap();
        try_declare_blocks(&to_declare_blockers(s), P1, &[(id, lode)]).is_ok()
    };
    let s = resolve_top(&paid);
    assert!(s.find_on_battlefield(P1, &STRIP_MINE).is_none());
    let s = act(&s, GameAction::pass(P0));
    let late = s.find_in_hand_named(P1, "Latecomer").unwrap();
    let s = settle(&cast_from(&s, P1, late, vec![], Payment::default()).unwrap());
    assert!(!blocks(&s, "Hill Giant"));
    assert!(!blocks(&s, "Latecomer"));
    assert!(blocks(&s, "Air Elemental"));
    // The land sacrificed in response: they can still block.
    let s = act(&paid, GameAction::pass(P0));
    let mine = bf(&s, P1, &STRIP_MINE);
    let i = ability_index(&s, mine, "Destroy target land");
    let forest = Target::Object(bf(&s, P1, &FOREST));
    let s = settle(&activate(&s, P1, mine, i, vec![forest], Payment::default()).unwrap());
    assert!(blocks(&s, "Hill Giant"));
}

/// Thrill-Kill Disciple: squad costs {1} and a discarded card each time; a
/// Junk token when it dies.
#[test]
fn thrill_kill_disciple_discards_for_its_squad() {
    let s = Scenario::new()
        .hand(P0, &[THRILL_KILL_DISCIPLE, FOREST, MOUNTAIN])
        .card_in_hand(P0, zap(2))
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand(P0, &THRILL_KILL_DISCIPLE).unwrap();
    let forest = AdditionalCost::Discard(s.find_in_hand(P0, &FOREST).unwrap());
    let mountain = AdditionalCost::Discard(s.find_in_hand(P0, &MOUNTAIN).unwrap());
    let go = |more: Vec<AdditionalCost>| cast_from(&s, P0, card, vec![], squad(2, more));
    assert!(go(vec![forest.clone()]).is_err());
    let s = settle(&go(vec![forest, mountain]).unwrap());
    let copies = tokens(&s, P0, "Thrill-Kill Disciple");
    assert_eq!(copies.len(), 2);
    let s = settle(&cast_zap(&s, P0, Target::Object(copies[0])));
    assert_eq!(tokens(&s, P0, "Junk").len(), 1);
}

/// Vault 21: House Gambit, I and II: discard, then draw.
#[test]
fn vault_21_house_gambit_discards_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_21_HOUSE_GAMBIT, SHOCK])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &VAULT_21_HOUSE_GAMBIT, vec![], Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Vault 21: House Gambit, III: a Treasure for each revealed nonland card
/// with another of its mana value; up to five, X is 0.
#[test]
fn vault_21_house_gambit_pays_for_matching_cards() {
    let x_spell = CardDefinition::sorcery(OracleId::new("test-x"), "X Spell", "{X}{R}")
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[VAULT_21_HOUSE_GAMBIT])
        .counters(P0, &VAULT_21_HOUSE_GAMBIT, CounterKind::lore(), 1)
        .hand(
            P0,
            &[
                SHOCK,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                SERRA_ANGEL,
                FOREST,
                HILL_GIANT,
            ],
        )
        .hand(P0, &[GLORY_SEEKER])
        .card_in_hand(P0, x_spell)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let id = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let treasures = |cards: Vec<ObjectId>| {
        let s = settle(&choose(&s, P0, cards));
        assert!(s.find_on_battlefield(P0, &VAULT_21_HOUSE_GAMBIT).is_none());
        tokens(&s, P0, "Treasure").len()
    };
    let x = s.find_in_hand_named(P0, "X Spell").unwrap();
    assert_eq!(treasures(vec![]), 0);
    assert_eq!(treasures(vec![id(&SHOCK), id(&GRIZZLY_BEARS)]), 0);
    // Three of mana value 1 and two of 2.
    let five = vec![
        id(&SHOCK),
        id(&LIGHTNING_BOLT),
        x,
        id(&GRIZZLY_BEARS),
        id(&GLORY_SEEKER),
    ];
    assert_eq!(treasures(five.clone()), 5);
    let some = vec![id(&SHOCK), x, id(&GRIZZLY_BEARS), id(&SERRA_ANGEL)];
    assert_eq!(treasures(some), 2);
    let refused = |objects: Vec<ObjectId>| {
        let answer = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(&s, answer, &ApplyFlags::NONE).is_err()
    };
    let mut six = five;
    six.push(id(&HILL_GIANT));
    assert!(refused(six), "up to five");
    assert!(refused(vec![id(&FOREST)]), "nonland");
}

/// Veronica, Dissident Scribe: may rummage as she attacks; Junk for the
/// first nonland discard of the turn only, a land before it aside.
#[test]
fn veronica_dissident_scribe_makes_junk_of_the_first_nonland_discard() {
    let discard = || {
        CardDefinition::instant(OracleId::new("test-discard"), "Toss", "{0}").spell(
            vec![],
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(1)),
            },
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VERONICA_DISSIDENT_SCRIBE])
        .hand(P0, &[FOREST, SHOCK, LIGHTNING_BOLT])
        .card_in_hand(P0, discard())
        .card_in_hand(P0, discard())
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let s = resolve_top(&attack_with(&s, &[&VERONICA_DISSIDENT_SCRIBE]));
    let id = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let toss = |s: &GameState, card: ObjectId| {
        let spell = s.find_in_hand_named(P0, "Toss").unwrap();
        let s = resolve_top(&cast_from(s, P0, spell, vec![], Payment::default()).unwrap());
        settle(&choose(&s, P0, vec![card]))
    };
    let no = settle(&choose(&s, P0, vec![]));
    assert_eq!(no.player(P0).hand.len(), 5);
    let land = settle(&choose(&s, P0, vec![id(&FOREST)]));
    assert_eq!(land.player(P0).hand.len(), 5, "discarded one, drew one");
    assert!(tokens(&land, P0, "Junk").is_empty());
    let first = toss(&land, id(&SHOCK));
    assert_eq!(tokens(&first, P0, "Junk").len(), 1);
    let second = toss(&first, id(&LIGHTNING_BOLT));
    assert_eq!(tokens(&second, P0, "Junk").len(), 1);
}

/// Wild Wasteland: two cards exiled in your upkeep to play this turn, and no
/// draw step.
#[test]
fn wild_wasteland_plays_from_exile_instead_of_drawing() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_WASTELAND])
        .library(P0, &[MOUNTAIN, FOREST, FOREST]);
    let s = Scenario::new().add_to(&s.turn(2).active_player(P1).step(Step::End).build());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
    let s = act(&s, GameAction::play_land(P0, exiled(&s, &MOUNTAIN)).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// P0's Bears wearing Plasma Caster, blocked by P1's Giant, with two energy;
/// the Angel isn't blocking.
fn caster_blocked() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .attached(P0, &PLASMA_CASTER, P0, &GRIZZLY_BEARS)
        .hand(P0, &[UNSUMMON, DISENCHANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    let s = settle(&attack_with(&s, &[&GRIZZLY_BEARS]));
    assert_eq!(energy(&s, P0), 2);
    let giant = bf(&s, P1, &HILL_GIANT);

    block(&to_declare_blockers(&s), P1, giant, bears)
}

/// Plasma Caster: only a creature blocking the equipped creature; heads
/// exiles it, tails is 1 damage.
#[test]
fn plasma_caster_flips_for_a_blocker() {
    let s = caster_blocked();
    let giant = bf(&s, P1, &HILL_GIANT);
    let fire = |s: &GameState, at: ObjectId| {
        use_ability(
            s,
            P0,
            &PLASMA_CASTER,
            "Flip a coin",
            vec![Target::Object(at)],
        )
    };
    assert!(fire(&s, bf(&s, P1, &AIR_ELEMENTAL)).is_err());
    let s = fire(&s, giant).unwrap();
    assert_eq!(energy(&s, P0), 0);
    let won = resolve_top(&with_coin(&s, true));
    assert_eq!(exiled_owned_by(&won, P1).len(), 1);
    let lost = resolve_top(&with_coin(&s, false));
    assert_eq!(lost.object(giant).unwrap().damage, 1);
    assert!(fire(&lost, giant).is_err(), "no energy left");
}

/// Ruling: Plasma Caster leaving the battlefield, or moved to another
/// creature, before the ability resolves doesn't stop it; the target no
/// longer blocking does.
#[test]
fn plasma_casters_ability_resolves_without_it_but_not_without_the_block() {
    let s = caster_blocked();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = use_ability(
        &s,
        P0,
        &PLASMA_CASTER,
        "Flip a coin",
        vec![Target::Object(giant)],
    )
    .unwrap();
    let s = with_coin(&s, true);
    let instant = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new("test-instant"), name, "{0}").spell(vec![], effect)
    };
    let caster = || Objects::Matching(ObjectFilter::permanent().subtype("Equipment"));
    let after = |effect: Effect| {
        let s = Scenario::new()
            .card_in_hand(P0, instant("Now", effect))
            .add_to(&s);
        let card = s.find_in_hand_named(P0, "Now").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        resolve_top(&with_coin(&s, true))
    };
    let gone = after(Effect::Destroy(caster()));
    assert!(gone.find_on_battlefield(P0, &PLASMA_CASTER).is_none());
    assert_eq!(exiled_owned_by(&gone, P1).len(), 1);
    let moved = after(Effect::Attach {
        what: caster(),
        to: Objects::Matching(ObjectFilter::creature().subtype("Angel")),
    });
    let angel = bf(&moved, P0, &SERRA_ANGEL);
    let on = bf(&moved, P0, &PLASMA_CASTER);
    assert_eq!(moved.object(on).unwrap().attached_to, Some(angel));
    assert_eq!(exiled_owned_by(&moved, P1).len(), 1);
    // The attacker gone: the Giant no longer blocks it.
    let unblocked = after(Effect::exile(Objects::Matching(
        ObjectFilter::creature().subtype("Bear"),
    )));
    assert!(unblocked.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Acquired Mutation: the enchanted creature gets +2/+2, is goaded by the
/// Aura's controller for as long as it's attached, and gives the defending
/// player two rad counters as it attacks.
#[test]
fn acquired_mutation_goads_and_irradiates() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &ACQUIRED_MUTATION, P1, &HILL_GIANT)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, giant), (5, 5));
    assert_eq!(s.goaders(giant), vec![P0]);
    assert!(s.goaders(bf(&s, P0, &GRIZZLY_BEARS)).is_empty());
    let declare = to_declare_attackers(&s);
    assert!(try_declare_attack(&declare, P1, &[], P0).is_err());
    let g = resolve_top(&attack(&declare, P1, &[giant], P0));
    assert_eq!((rad(&g, P0), rad(&g, P1)), (2, 0));
    assert_eq!(g.goaders(giant), vec![P0], "it stays goaded");
    let mut gone = s.clone();
    let aura = bf(&s, P0, &ACQUIRED_MUTATION);
    gone.object_mut(aura).unwrap().attached_to = None;
    let gone = to_declare_attackers(&gone);
    assert!(gone.goaders(giant).is_empty());
    assert!(try_declare_attack(&gone, P1, &[], P0).is_ok());
}

/// Assaultron Dominator: with the attacker gone, a paid-for counter goes
/// nowhere (rule 400.7), least of all on its card in the graveyard.
#[test]
fn assaultron_dominators_counter_needs_the_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASSAULTRON_DOMINATOR, ORNITHOPTER])
        .card_in_hand(P0, zap(2))
        .build();
    let s = with_counters(&s, P0, CounterKind::energy(), 1);
    let s = attack_with(&s, &[&ORNITHOPTER]);
    let thopter = Target::Object(bf(&s, P0, &ORNITHOPTER));
    let mut s = resolve_top(&cast_zap(&s, P0, thopter));
    s = resolve_top(&s);
    while s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    let card = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    assert_eq!(plus_ones(&s, card), 0);
    assert_eq!(plus_ones(&s, bf(&s, P0, &ASSAULTRON_DOMINATOR)), 0);
}

/// Bottle-Cap Blast: damage already marked counts toward the excess, and a
/// planeswalker's is what's over its loyalty.
#[test]
fn bottle_cap_blast_counts_marked_damage_and_loyalty() {
    let s = Scenario::new()
        .hand(P0, &[BOTTLE_CAP_BLAST])
        .card_in_hand(P0, zap(3))
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Red, 5)
        .build();
    let blast = |s: &GameState, t: ObjectId| {
        let t = vec![Target::Object(t)];
        let s = settle(&cast(s, P0, &BOTTLE_CAP_BLAST, t, Payment::from_pool()));
        tokens(&s, P0, "Treasure").len()
    };
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    assert_eq!(blast(&s, jace), 2);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let hurt = settle(&cast_zap(&s, P0, Target::Object(angel)));
    assert_eq!(blast(&hurt, angel), 4);
}

/// Grim Reaper's Sprint cast in the second main phase: a combat phase after
/// it, then the end step.
#[test]
fn grim_reapers_sprint_in_the_second_main_phase() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .hand(P0, &[GRIM_REAPERS_SPRINT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GRIM_REAPERS_SPRINT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.turn.step, Step::End | Step::PostcombatMain) && s.priority.is_some()
    });
    assert_eq!(s.turn.step, Step::End);
    assert_eq!(s.player(P1).life, 16);
}

/// Ian the Reckless, rule 700.9: an opponent's Aura isn't a modification;
/// your own and any Equipment are.
#[test]
fn ian_the_reckless_is_modified_by_equipment_and_your_auras() {
    let triggers = |owner: PlayerId, what: &OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[IAN_THE_RECKLESS])
            .attached(owner, what, P0, &IAN_THE_RECKLESS)
            .build();
        let s = attack_with(&s, &[&IAN_THE_RECKLESS]);
        !s.stack.is_empty() || s.pending.is_some()
    };
    assert!(triggers(P0, &HOLY_STRENGTH));
    assert!(!triggers(P1, &HOLY_STRENGTH));
    assert!(triggers(P0, &BONESPLITTER));
    assert!(triggers(P1, &BONESPLITTER));
}

/// Ian the Reckless aimed at yourself: his power to you, twice.
#[test]
fn ian_the_reckless_may_aim_at_you_too() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IAN_THE_RECKLESS])
        .counters(P0, &IAN_THE_RECKLESS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = attack_with(&s, &[&IAN_THE_RECKLESS]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(option(&s, P0, 1).player(P0).life, 14);
}

/// Junk Jet: with the Equipment gone, the creature it was last attached to
/// (rule 608.2h); attached to nothing, nothing happens.
#[test]
fn junk_jet_doubles_the_creature_it_was_last_on() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .attached(P0, &JUNK_JET, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let double = |s: &GameState| {
        let jet = bf(s, P0, &JUNK_JET);
        let cost = sacrificing(bf(s, P0, &SOL_RING));
        activate(s, P0, jet, ability_index(s, jet, "Double"), vec![], cost).unwrap()
    };
    let gone = happens(
        &double(&s),
        P0,
        Effect::Destroy(all(ObjectFilter::permanent().subtype("Equipment"))),
    );
    assert!(gone.find_on_battlefield(P0, &JUNK_JET).is_none());
    assert_eq!(pt(&settle(&gone), bears), (4, 2));
    let loose = Scenario::new()
        .battlefield(P0, &[JUNK_JET, GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&loose, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&settle(&double(&loose)), bears), (2, 2));
}

/// Mysterious Stranger: a target gone in response leaves one card exiled,
/// so there's no copy.
#[test]
fn mysterious_stranger_needs_both_cards_exiled() {
    let s = Scenario::new()
        .hand(P0, &[MYSTERIOUS_STRANGER])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &MYSTERIOUS_STRANGER, vec![], Payment::from_pool());
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        let bolt = Target::Object(s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap());
        let shock = Target::Object(s.find_in_graveyard(P1, &SHOCK).unwrap());
        s = choose_targets(&s, P0, vec![bolt, shock]);
    }
    let bolt = ObjectFilter::card_in_graveyard().you_own();
    let s = settle(&happens(&s, P0, Effect::ReturnToHand(all(bolt))));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Ruling: Powder Ganger gone before its squad ability resolves still
/// brings the token copies.
#[test]
fn powder_gangers_squad_comes_without_it() {
    let s = Scenario::new()
        .hand(P0, &[POWDER_GANGER])
        .card_in_hand(P0, zap(2))
        .mana(P0, ManaType::Red, 7)
        .build();
    let card = s.find_in_hand(P0, &POWDER_GANGER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], squad(2, vec![])).unwrap());
    let ganger = Target::Object(bf(&s, P0, &POWDER_GANGER));
    let s = settle(&cast_zap(&s, P0, ganger));
    assert!(s.find_in_graveyard(P0, &POWDER_GANGER).is_some());
    assert_eq!(tokens(&s, P0, "Powder Ganger").len(), 2);
}

/// Rose, Cutthroat Raider: raid counts an attacker that has died since;
/// a Junk sacrificed to anything gives {R}, another artifact doesn't.
#[test]
fn rose_cutthroat_raider_remembers_the_attack_and_any_sacrifice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROSE_CUTTHROAT_RAIDER, GRIZZLY_BEARS, SOL_RING])
        .card_in_hand(P0, zap(2))
        .build();
    let s = attack_with(&s, &[&GRIZZLY_BEARS]);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = settle(&cast_zap(&s, P0, bears));
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority.is_some()
    }));
    assert_eq!(tokens(&s, P0, "Junk").len(), 1);
    let sacrifice = |s: &GameState, what: ObjectFilter| {
        let s = happens(s, P0, Effect::sacrifice(all(what)));
        settle(&s).player(P0).mana_pool.get(ManaType::Red)
    };
    assert_eq!(sacrifice(&s, ObjectFilter::permanent().subtype("Junk")), 1);
    let ring = ObjectFilter::permanent()
        .with_type(CardType::Artifact)
        .not_type(CardType::Creature)
        .with(Predicate::Not(Box::new(Predicate::Subtype(vec![
            "Junk".into(),
        ]))));
    assert_eq!(sacrifice(&s, ring), 0);
}

/// The Motherlode, Excavator: destroyed before the reflexive ability
/// resolves, it still digs up the land and stops the blocks, of creatures
/// that lose flying afterwards too, for this turn only.
#[test]
fn the_motherlode_excavators_dig_outlasts_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_MOTHERLODE_EXCAVATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[STRIP_MINE, MISHRAS_FACTORY, AIR_ELEMENTAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = with_counters(&s, P0, CounterKind::energy(), 4);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack_with(&s, &[&THE_MOTHERLODE_EXCAVATOR, &GRIZZLY_BEARS]);
    let s = option(&resolve_top(&s), P0, 0);
    let mine = Target::Object(bf(&s, P1, &STRIP_MINE));
    let s = choose_targets(&s, P0, vec![mine]);
    let lode = ObjectFilter::creature().subtype("Robot");
    let s = settle(&happens(&s, P0, Effect::Destroy(all(lode))));
    assert!(
        s.find_on_battlefield(P0, &THE_MOTHERLODE_EXCAVATOR)
            .is_none()
    );
    assert!(s.find_on_battlefield(P1, &STRIP_MINE).is_none());
    assert!(s.find_on_battlefield(P1, &MISHRAS_FACTORY).is_some());
    let elemental = bf(&s, P1, &AIR_ELEMENTAL);
    let blocks = |s: &GameState| {
        try_declare_blocks(&to_declare_blockers(s), P1, &[(elemental, bears)]).is_ok()
    };
    assert!(blocks(&s));
    let grounded = CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    };
    let s = happens(
        &s,
        P0,
        Effect::until_end_of_turn(
            all(ObjectFilter::creature().subtype("Elemental")),
            ContinuousEffectKind::Characteristics(grounded),
        ),
    );
    assert!(!s.has_keyword(elemental, Keyword::Flying));
    assert!(!blocks(&s));
}

/// Vault 21: House Gambit with an empty hand: nothing to discard, still a
/// card.
#[test]
fn vault_21_house_gambit_draws_without_a_discard() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_21_HOUSE_GAMBIT])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(&s, P0, &VAULT_21_HOUSE_GAMBIT, vec![], Payment::from_pool());
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Veronica, Dissident Scribe: a land and nonlands discarded together make
/// one Junk; a nonland discarded earlier in the turn, before she came or
/// since moved elsewhere, was the first time.
#[test]
fn veronica_dissident_scribe_counts_every_discard_of_the_turn() {
    let toss = |s: &GameState| {
        let hand = Effect::Discard {
            player: PlayerRef::Controller,
            count: None,
        };
        settle(&happens(s, P0, hand))
    };
    let start = || Scenario::new().hand(P0, &[FOREST, SHOCK, LIGHTNING_BOLT]);
    let s = toss(
        &start()
            .battlefield(P0, &[VERONICA_DISSIDENT_SCRIBE])
            .build(),
    );
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(tokens(&s, P0, "Junk").len(), 1);
    // The cards are exiled from the graveyard, and another is discarded.
    let s = happens(
        &s,
        P0,
        Effect::exile(all(ObjectFilter::card_in_graveyard())),
    );
    let again = |s: &GameState| {
        let s = Scenario::new().hand(P0, &[GRIZZLY_BEARS]).add_to(s);
        tokens(&toss(&s), P0, "Junk").len()
    };
    assert_eq!(again(&s), 1);
    // Before she came.
    let s = toss(&start().build());
    let s = Scenario::new()
        .battlefield(P0, &[VERONICA_DISSIDENT_SCRIBE])
        .add_to(&s);
    assert_eq!(again(&s), 0);
}

/// Wild Wasteland: both cards may be played, but only that turn.
#[test]
fn wild_wasteland_permission_ends_with_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WILD_WASTELAND])
        .library(P0, &[ORNITHOPTER, FOREST, MOUNTAIN, MOUNTAIN]);
    let s = settle(&at_upkeep_of(s, P0));
    let main = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        })
    };
    let turn = s.turn.number;
    let s = main(&s, turn);
    let (thopter, forest) = (exiled(&s, &ORNITHOPTER), exiled(&s, &FOREST));
    let play = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE,
        )
    };
    let both = settle(&cast_from(&s, P0, thopter, vec![], Payment::default()).unwrap());
    assert!(both.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(play(&both).is_ok());
    let later = Scenario::new().unknown_library(P1, 3).add_to(&s);
    let later = advance_until(&later, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::Upkeep
    });
    let later = main(&settle(&later), turn + 2);
    assert!(play(&later).is_err());
    assert!(cast_from(&later, P0, thopter, vec![], Payment::default()).is_err());
}
