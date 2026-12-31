//! New Capenna Commander, multicolored cards (and Jolene and Phabine, whose
//! files are in `plst`).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn kind(name: &str) -> CounterKind {
    CounterKind::Named(name.into())
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    counters(s, id, &CounterKind::PlusOnePlusOne)
}

fn named_on(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name.trim_end_matches(" Token") == name)
        .collect()
}

/// Casts the modal `card` from P0's hand with these modes, leaving it on the
/// stack.
fn cast_modes(s: &GameState, card: &OracleId, modes: &[usize], targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .modes(modes.to_vec())
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Attacks P1 with these, and lets a "whenever you attack" ability target
/// the first of them; it's on the stack.
fn attack_targeting(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(attackers[0])])
    } else {
        s
    }
}

/// Agent's Toolkit: it enters with its four counters; each creature you
/// control entering may take one, of the kind you choose.
#[test]
fn agents_toolkit_hands_out_its_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AGENTS_TOOLKIT, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let s = play(&s, P0, &AGENTS_TOOLKIT, vec![]);
    let toolkit = bf(&s, P0, &AGENTS_TOOLKIT);
    let kinds = [
        CounterKind::PlusOnePlusOne,
        kind("flying"),
        kind("deathtouch"),
        CounterKind::shield(),
    ];
    assert!(kinds.iter().all(|k| counters(&s, toolkit, k) == 1));
    let s = resolve_top(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let no = option(&s, P0, 0);
    assert!(kinds.iter().all(|k| counters(&no, toolkit, k) == 1));
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CounterKind { .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let s = option(&s, P0, 0);
    let moved: Vec<_> = kinds
        .iter()
        .filter(|k| counters(&s, bears, k) == 1)
        .collect();
    assert_eq!(moved.len(), 1);
    assert_eq!(counters(&s, toolkit, moved[0]), 0);
    // A Clue: {2}, sacrifice: draw (its shield counter doesn't stop that).
    let s = Scenario::new().unknown_library(P0, 1).add_to(&s);
    let s = resolve_top(&use_ability(&s, P0, &AGENTS_TOOLKIT, "Draw a card", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, &AGENTS_TOOLKIT).is_some());
}

/// Rules 614.5 / 614.16: Agent's Toolkit enters with its four counters by one
/// replacement effect, so Doubling Season doubles every kind.
#[test]
fn agents_toolkit_enters_with_twice_each_counter_beside_doubling_season() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[AGENTS_TOOLKIT])
        .build();
    let s = play(&s, P0, &AGENTS_TOOLKIT, vec![]);
    let toolkit = bf(&s, P0, &AGENTS_TOOLKIT);
    for k in [
        CounterKind::PlusOnePlusOne,
        kind("flying"),
        kind("deathtouch"),
        CounterKind::shield(),
    ] {
        assert_eq!(counters(&s, toolkit, &k), 2, "{k:?}");
    }
}

/// Anhelo, the Painter: only the first instant or sorcery spell each turn
/// has casualty 2, whatever else was cast before it.
#[test]
fn anhelo_gives_casualty_to_the_first_instant_or_sorcery() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ANHELO_THE_PAINTER, HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, MEMNITE])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    let casualty = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Casualty(id)],
        ..Payment::from_pool()
    };
    let bolt =
        |s: &GameState, p: Payment| try_cast(s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], p);
    let memnite = bf(&s, P0, &MEMNITE);
    assert!(bolt(&s, casualty(memnite)).is_err(), "power 1");
    let mut s1 = bolt(&s, casualty(bf(&s, P0, &GRIZZLY_BEARS))).unwrap();
    while !s1.stack.is_empty() {
        s1 = match s1.pending {
            Some(_) => choose_targets(&s1, P0, vec![Target::Player(P1)]),
            None => resolve_top(&s1),
        };
    }
    assert_eq!(s1.player(P1).life, 14);
    assert!(
        bolt(&s1, casualty(bf(&s1, P0, &HILL_GIANT))).is_err(),
        "the second"
    );
    assert!(bolt(&s1, Payment::from_pool()).is_ok());
}

/// Brokers Confluence: proliferate twice and phase a creature out; and all
/// its targets illegal, it doesn't proliferate.
#[test]
fn brokers_confluence_repeats_and_fizzles() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BROKERS_CONFLUENCE, MURDER])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let cast = cast_modes(&s, &BROKERS_CONFLUENCE, &[0, 0, 1], vec![obj(giant)]);
    let s = resolve_top(&cast);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    assert_eq!(plus_ones(&s, bears), 3);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "phased out"
    );
    let s = resolve_top(&play(&cast, P0, &MURDER, vec![obj(giant)]));
    assert!(s.pending.is_none());
    assert_eq!(plus_ones(&s, bears), 1);
}

/// Brokers Confluence: it counters a triggered ability.
#[test]
fn brokers_confluence_counters_an_ability() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[BROKERS_CONFLUENCE, SIEGE_RHINO])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &SIEGE_RHINO, vec![]);
    let ability = Target::Object(s.stack[0].ability_id.unwrap());
    let s = cast_modes(
        &s,
        &BROKERS_CONFLUENCE,
        &[1, 1, 2],
        vec![obj(giant), obj(giant), ability],
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 20);
}

/// Cabaretti Confluence: two copies of a creature, both with haste, both
/// in the team pump, both sacrificed at the next end step.
#[test]
fn cabaretti_confluence_copies_then_pumps() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING, HILL_GIANT])
        .hand(P0, &[CABARETTI_CONFLUENCE, CABARETTI_CONFLUENCE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let twice = cast_modes(
        &s,
        &CABARETTI_CONFLUENCE,
        &[0, 0, 2],
        vec![obj(bears), obj(bears), Target::Player(P0)],
    );
    let twice = resolve_top(&twice);
    let team = named_on(&twice, P0, "Grizzly Bears");
    assert_eq!(team.len(), 3);
    for id in &team {
        assert_eq!(pt(&twice, *id), (3, 3));
        assert!(twice.has_keyword(*id, Keyword::FirstStrike));
        assert_eq!(twice.has_keyword(*id, Keyword::Haste), *id != bears);
    }
    let end = through_end_step(&twice);
    assert_eq!(named_on(&end, P0, "Grizzly Bears"), vec![bears]);
    // Exile an artifact; pump the other player's creatures instead.
    let ring = bf(&s, P1, &SOL_RING);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_modes(
        &s,
        &CABARETTI_CONFLUENCE,
        &[1, 2, 2],
        vec![obj(ring), Target::Player(P1), Target::Player(P1)],
    );
    let s = resolve_top(&s);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(pt(&s, giant), (5, 5));
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Cryptic Pursuit: a spell cast from hand manifests the top card; a
/// face-down creature dying is exiled if it's an instant or sorcery card,
/// castable until the end of your next turn.
#[test]
fn cryptic_pursuit_recasts_a_manifested_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CRYPTIC_PURSUIT, MOUNTAIN])
        .hand(P0, &[SHOCK, MURDER])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let face_down = |s: &GameState| {
        let filter = ObjectFilter::creature().face_down(true);
        s.objects_matching(&filter, P0, None)
    };
    let manifested = face_down(&s);
    assert_eq!(manifested.len(), 1);
    assert_eq!(pt(&s, manifested[0]), (2, 2));
    // Murder manifests the Bears, then kills the Lightning Bolt.
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![obj(manifested[0])],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(face_down(&s).len(), 1, "the Bears");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let mountain = bf(&s, P0, &MOUNTAIN);
    let targets = vec![Target::Player(P1)];
    let s1 = cast_from(&s, P0, bolt, targets, Payment::tap(&[mountain])).unwrap();
    // Cast from exile, not from hand: nothing is manifested.
    assert_eq!(s1.stack.len(), 1);
    let late = advance_until(&s, |s| s.turn.number == 4 && s.priority == Some(P0));
    let targets = vec![Target::Player(P1)];
    assert!(cast_from(&late, P0, bolt, targets, Payment::tap(&[mountain])).is_err());
}

/// Cryptic Pursuit: a face-down creature card that dies stays in the
/// graveyard.
#[test]
fn cryptic_pursuit_leaves_other_cards_in_the_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CRYPTIC_PURSUIT])
        .hand(P0, &[SHOCK, MURDER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let filter = ObjectFilter::creature().face_down(true);
    let bears = s.objects_matching(&filter, P0, None)[0];
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MURDER,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(exiled_owned_by(&s, P0).is_empty());
}

/// Denry Klin: it enters with the counter you choose, and gives a nontoken
/// creature as many of each kind as it has (itself included, as it enters).
#[test]
fn denry_klin_shares_its_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DENRY_KLIN_EDITOR_IN_CHIEF])
        .build();
    let s = play(&s, P0, &DENRY_KLIN_EDITOR_IN_CHIEF, vec![]);
    let s = resolve_stack(&option(&s, P0, 1));
    let denry = bf(&s, P0, &DENRY_KLIN_EDITOR_IN_CHIEF);
    assert_eq!(counters(&s, denry, &kind("first strike")), 2);
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DENRY_KLIN_EDITOR_IN_CHIEF])
        .counters(
            P0,
            &DENRY_KLIN_EDITOR_IN_CHIEF,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .counters(P0, &DENRY_KLIN_EDITOR_IN_CHIEF, kind("vigilance"), 1)
        .hand(P0, &[GRIZZLY_BEARS, MURDER])
        .build();
    let denry = bf(&s, P0, &DENRY_KLIN_EDITOR_IN_CHIEF);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let given = resolve_top(&s);
    assert_eq!(plus_ones(&given, bears), 2);
    assert_eq!(counters(&given, bears, &kind("vigilance")), 1);
    assert_eq!(plus_ones(&given, denry), 2, "it keeps its own");
    // Dead by then, Denry's counters as it last existed are used.
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(denry)]));
    assert_eq!(plus_ones(&s, bears), 2);
    // Without counters, nothing triggers.
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[DENRY_KLIN_EDITOR_IN_CHIEF])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    assert!(play(&s, P0, &GRIZZLY_BEARS, vec![]).stack.is_empty());
}

/// Grime Gorger: one card of each type at most; an artifact creature card
/// may go as the artifact with another creature card beside it.
#[test]
fn grime_gorger_exiles_one_of_each_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIME_GORGER])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[MEMNITE, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let gorger = bf(&s, P0, &GRIME_GORGER);
    let mut s = resolve_top(&attack(&s, P0, &[gorger], P1));
    let in_yard = |s: &GameState, card: &OracleId| s.find_in_graveyard(P1, card).unwrap();
    let (memnite, bears, giant) = (
        in_yard(&s, &MEMNITE),
        in_yard(&s, &GRIZZLY_BEARS),
        in_yard(&s, &HILL_GIANT),
    );
    let forest = in_yard(&s, &FOREST);
    let none = {
        let mut s = s.clone();
        while s.pending.is_some() {
            s = choose(&s, P0, vec![]);
        }
        s
    };
    assert_eq!(plus_ones(&none, gorger), 0);
    // Artifact: Memnite. Creature: one of the two others, never both.
    s = choose(&s, P0, vec![memnite]);
    let both = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears, giant],
    };
    assert!(apply(&s, both, &ApplyFlags::NONE).is_err());
    s = choose(&s, P0, vec![bears]);
    s = choose(&s, P0, vec![forest]);
    assert!(s.pending.is_none());
    assert_eq!(plus_ones(&s, gorger), 3);
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Jolene, the Plunder Queen: attacking the opponent makes a Treasure and
/// one more; an attack on you makes none; five Treasures buy five counters.
#[test]
fn jolene_plunders() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[JOLENE_THE_PLUNDER_QUEEN, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let jolene = bf(&s, P0, &JOLENE_THE_PLUNDER_QUEEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[jolene, bears], P1);
    assert_eq!(s.stack.len(), 1, "once for the attack");
    let s = resolve_top(&s);
    assert_eq!(named_on(&s, P0, "Treasure").len(), 2);
    let s = Scenario::new()
        .battlefield(P0, &[JOLENE_THE_PLUNDER_QUEEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(attack(&s, P1, &[bears], P0).stack.is_empty());

    let treasure = |n: usize| {
        let token = || CardDefinition::artifact_token("Treasure", &["Treasure"]);
        let scenario = Scenario::new().battlefield(P0, &[JOLENE_THE_PLUNDER_QUEEN]);
        (0..n)
            .fold(scenario, |s, _| s.permanent(P0, token()))
            .build()
    };
    let buy = |s: &GameState| {
        let jolene = bf(s, P0, &JOLENE_THE_PLUNDER_QUEEN);
        let costs = named_on(s, P0, "Treasure");
        let payment = Payment {
            additional: costs.into_iter().map(AdditionalCost::Sacrifice).collect(),
            ..Payment::from_pool()
        };
        let i = ability_index(s, jolene, "Sacrifice five Treasures");
        activate(s, P0, jolene, i, vec![], payment).map(|s| (resolve_top(&s), jolene))
    };
    assert!(buy(&treasure(4)).is_err());
    let (s, jolene) = buy(&treasure(5)).unwrap();
    assert_eq!(pt(&s, jolene), (7, 7));
    assert!(named_on(&s, P0, "Treasure").is_empty());
}

/// Kamiz: the target can't be blocked and connives; its new power decides
/// which other attacker may gain double strike.
#[test]
fn kamiz_connives_then_gives_double_strike() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KAMIZ_OBSCURA_OCULUS,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[WALL_OF_STONE])
        .library(P0, &[SHOCK])
        .unknown_library(P0, 2)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&attack_targeting(&s, &[bears, lions, giant]));
    // The nonland Shock discarded: a 3/3, so the Lions (2) and not the
    // Giant (3).
    assert_eq!(pt(&s, bears), (3, 3));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![lions])
    } else {
        s
    };
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
    assert!(!s.has_keyword(giant, Keyword::DoubleStrike));
    let s = to_declare_blockers(&s);
    let wall = bf(&s, P1, &WALL_OF_STONE);
    assert!(try_declare_blocks(&s, P1, &[(wall, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(wall, giant)]).is_ok());
}

/// Life Insurance: extort on each spell, and each nontoken creature's death
/// (anyone's) costs 1 life for a Treasure.
#[test]
fn life_insurance_pays_out_for_nontoken_creatures() {
    let token = CardDefinition::creature_token("Bird", &[], &["Bird"], 1, 1);
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LIFE_INSURANCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, token)
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let bird = named_on(&s, P1, "Bird")[0];
    let shock = |s: &GameState, id: ObjectId, extort: bool| {
        let s = cast(s, P0, &SHOCK, vec![obj(id)], Payment::from_pool());
        let s = resolve_top(&s);
        resolve_stack(&pay(&s, P0, extort.then(Payment::from_pool)))
    };
    let s = shock(&s, bird, true);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    assert!(named_on(&s, P0, "Treasure").is_empty());
    let s = shock(&s, bears, false);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    assert_eq!(named_on(&s, P0, "Treasure").len(), 1);
}

/// Obscura Confluence: a creature shrunk to 1/1, the same one conniving,
/// and the target player choosing which creature card to return.
#[test]
fn obscura_confluence_shrinks_connives_and_returns() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .library(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[OBSCURA_CONFLUENCE])
        .build();
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let targets = vec![obj(dragon), obj(dragon), Target::Player(P1)];
    let s = resolve_top(&cast_modes(&s, &OBSCURA_CONFLUENCE, &[0, 1, 2], targets));
    // Its controller drew and discarded the Bolt: a +1/+1 counter.
    assert_eq!(pt(&s, dragon), (2, 2));
    assert!(!s.has_keyword(dragon, Keyword::Flying));
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P1, vec![giant]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Oskar, Rubbish Reclaimer: {1} less for each different mana value in the
/// graveyard (a land's is 0).
#[test]
fn oskar_costs_less_for_different_mana_values() {
    let with = |black: u32| {
        Scenario::new()
            .graveyard(P0, &[FOREST, SHOCK, LIGHTNING_BOLT, GRIZZLY_BEARS])
            .hand(P0, &[OSKAR_RUBBISH_RECLAIMER])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, black)
            .build()
    };
    // Values 0, 1 and 2: {U}{B} is left.
    let go = |s: &GameState| {
        try_cast(
            s,
            P0,
            &OSKAR_RUBBISH_RECLAIMER,
            vec![],
            Payment::from_pool(),
        )
    };
    assert!(go(&with(1)).is_ok());
    let mut dearer = with(1);
    dearer = Scenario::new().add_to(&dearer);
    assert!(go(&dearer).is_ok());
    let s = Scenario::new()
        .graveyard(P0, &[SHOCK, LIGHTNING_BOLT])
        .hand(P0, &[OSKAR_RUBBISH_RECLAIMER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    assert!(go(&s).is_err(), "one value: {{2}}{{U}}{{B}}");
}

/// Oskar: a nonland card discarded may be cast from the graveyard at once,
/// for its cost; a land isn't offered.
#[test]
fn oskar_casts_the_discarded_card() {
    let discarding = |card: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[OSKAR_RUBBISH_RECLAIMER])
            .hand(P0, &[TORMENTING_VOICE, card.clone()])
            .unknown_library(P0, 4)
            .build();
        let id = s.find_in_hand(P0, card).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(id)],
            ..Payment::from_pool()
        };
        cast(&s, P0, &TORMENTING_VOICE, vec![], payment)
    };
    let s = resolve_top(&discarding(&GRIZZLY_BEARS));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        cast_from(&no, P0, bears, vec![], Payment::from_pool()).is_err(),
        "too late"
    );
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    assert!(
        resolve_top(&s)
            .find_on_battlefield(P0, &GRIZZLY_BEARS)
            .is_some()
    );
    assert_eq!(discarding(&FOREST).stack.len(), 1, "a land doesn't trigger");
}

/// Perrie, the Pulverizer: a shield counter as it enters; attacking, +X/+X
/// for the different kinds of counters among your permanents.
#[test]
fn perrie_counts_kinds_of_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PERRIE_THE_PULVERIZER])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &PERRIE_THE_PULVERIZER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(counters(&s, bears, &CounterKind::shield()), 1);
    let s = Scenario::new()
        .battlefield(P0, &[PERRIE_THE_PULVERIZER, GRIZZLY_BEARS, SOL_RING])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::shield(), 2)
        .counters(P0, &SOL_RING, kind("charge"), 3)
        .counters(P0, &PERRIE_THE_PULVERIZER, CounterKind::shield(), 1)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .step(Step::DeclareAttackers)
        .build();
    let perrie = bf(&s, P0, &PERRIE_THE_PULVERIZER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[perrie], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    // Shield and charge: 2.
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Phabine: a Citizen for each land revealed, then +1/+1 for each nonland
/// (the new Citizens too), then each player draws.
#[test]
fn phabine_holds_a_parley() {
    for (mine, theirs, citizens, bonus) in [
        (FOREST, SHOCK, 1, 1),
        (FOREST, ISLAND, 2, 0),
        (SHOCK, SHOCK, 0, 2),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[PHABINE_BOSSS_CONFIDANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, std::slice::from_ref(&mine))
            .library(P1, std::slice::from_ref(&theirs))
            .build();
        let s = resolve_top(&advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        }));
        let made = named_on(&s, P0, "Citizen");
        assert_eq!(made.len(), citizens);
        for id in &made {
            assert_eq!(pt(&s, *id), (1 + bonus, 1 + bonus));
            assert!(s.has_keyword(*id, Keyword::Haste));
        }
        let phabine = bf(&s, P0, &PHABINE_BOSSS_CONFIDANT);
        assert_eq!(pt(&s, phabine), (3 + bonus, 6 + bonus));
        assert!(!s.has_keyword(phabine, Keyword::Haste), "not a token");
        assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
        assert!(s.find_in_hand(P0, &mine).is_some());
        assert!(s.find_in_hand(P1, &theirs).is_some());
    }
}

/// Prosperous Partnership: two Citizens, and three untapped creatures (even
/// ones that just entered) tap for a Treasure.
#[test]
fn prosperous_partnership_taps_three_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PROSPEROUS_PARTNERSHIP])
        .build();
    let s = resolve_top(&play(&s, P0, &PROSPEROUS_PARTNERSHIP, vec![]));
    let mut team = named_on(&s, P0, "Citizen");
    assert_eq!(team.len(), 2);
    team.push(bf(&s, P0, &GRIZZLY_BEARS));
    let source = bf(&s, P0, &PROSPEROUS_PARTNERSHIP);
    let i = ability_index(&s, source, "Create a Treasure");
    assert!(activate(&s, P0, source, i, vec![], tapping(&team[..2])).is_err());
    let s = resolve_top(&activate(&s, P0, source, i, vec![], tapping(&team)).unwrap());
    assert_eq!(named_on(&s, P0, "Treasure").len(), 1);
    assert!(team.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Riveteers Confluence: draw and lose 1; 1 damage to each creature and
/// planeswalker you don't control; a land from hand or graveyard, tapped.
#[test]
fn riveteers_confluence_does_all_three() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MEMNITE])
        .battlefield(P1, &[SAVANNAH_LIONS, JACE_BELEREN])
        .graveyard(P0, &[FOREST])
        .hand(P0, &[RIVETEERS_CONFLUENCE, ISLAND])
        .unknown_library(P0, 2)
        .build();
    let jace = bf(&s, P1, &JACE_BELEREN);
    let loyalty = counters(&s, jace, &CounterKind::Loyalty);
    let s = resolve_top(&cast_modes(&s, &RIVETEERS_CONFLUENCE, &[0, 1, 2], vec![]));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(counters(&s, jace, &CounterKind::Loyalty), loyalty - 1);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Syrix: at an end step after a creature card left your graveyard, a
/// Phoenix deals damage equal to its power; not when only another card did.
#[test]
fn syrix_burns_when_a_creature_card_left_the_graveyard() {
    let setup = |spell: &OracleId, card: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[SYRIX_CARRIER_OF_THE_FLAME, CHANDRAS_PHOENIX])
            .hand(P0, std::slice::from_ref(spell))
            .graveyard(P0, std::slice::from_ref(card))
            .unknown_library(P1, 2)
            .build();
        let target = s.find_in_graveyard(P0, card).unwrap();
        let s = play(&s, P0, spell, vec![obj(target)]);
        advance_until(&s, |s| s.turn.step == Step::End)
    };
    let s = setup(&RAISE_DEAD, &GRIZZLY_BEARS);
    let phoenix = bf(&s, P0, &CHANDRAS_PHOENIX);
    let s = choose_targets(&s, P0, vec![obj(phoenix), Target::Player(P1)]);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
    let s = setup(&RELEARN, &SHOCK);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Syrix: another Phoenix dying lets you cast it from the graveyard then
/// and there, for its cost; dying together with the other, it doesn't.
#[test]
fn syrix_rises_when_another_phoenix_dies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHANDRAS_PHOENIX])
        .graveyard(P0, &[SYRIX_CARRIER_OF_THE_FLAME])
        .hand(P0, &[MURDER])
        .build();
    let phoenix = bf(&s, P0, &CHANDRAS_PHOENIX);
    let syrix = s
        .find_in_graveyard(P0, &SYRIX_CARRIER_OF_THE_FLAME)
        .unwrap();
    assert!(cast_from(&s, P0, syrix, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&play(&s, P0, &MURDER, vec![obj(phoenix)]));
    let no = option(&s, P0, 0);
    assert!(cast_from(&no, P0, syrix, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast_from(&s, P0, syrix, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &SYRIX_CARRIER_OF_THE_FLAME)
            .is_some()
    );
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHANDRAS_PHOENIX, SYRIX_CARRIER_OF_THE_FLAME])
        .hand(P0, &[WRATH_OF_GOD])
        .build();
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    assert!(
        s.find_in_graveyard(P0, &SYRIX_CARRIER_OF_THE_FLAME)
            .is_some()
    );
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Bess, Soul Nourisher: a counter for other creatures with base power and
/// toughness 1/1 entering together, and her counters pump them.
#[test]
fn bess_nourishes_ones() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BESS_SOUL_NOURISHER, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .counters(P0, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[RAISE_THE_ALARM, HILL_GIANT])
        .build();
    let bess = bf(&s, P0, &BESS_SOUL_NOURISHER);
    assert!(play(&s, P0, &HILL_GIANT, vec![]).stack.is_empty());
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert_eq!(s.stack.len(), 1, "both at once");
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, bess), 1);
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bess], P1));
    assert_eq!(pt(&s, named_on(&s, P0, "Soldier")[0]), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &LLANOWAR_ELVES)), (3, 3));
    assert_eq!(
        pt(&s, bf(&s, P0, &GRIZZLY_BEARS)),
        (1, 1),
        "its base is 2/2"
    );
    assert_eq!(pt(&s, bess), (2, 2));
}

/// Henzie: creature spells with mana value 4 or more may be blitzed for
/// their mana cost.
#[test]
fn henzie_gives_big_creatures_blitz() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HENZIE_TOOLBOX_TORRE])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let blitz = |c: &OracleId| {
        let paid = Payment {
            alternative: Some(AlternativeCost::Blitz),
            ..Payment::from_pool()
        };
        try_cast(&s, P0, c, vec![], paid)
    };
    assert!(blitz(&GRIZZLY_BEARS).is_err());
    let s = resolve_top(&blitz(&HILL_GIANT).unwrap());
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "Grizzly Bears and the drawn card"
    );
}

/// Kros, Defense Contractor: counters you put on an opponent's creature tap
/// and goad it, with trample until your next turn.
#[test]
fn kros_taps_and_goads() {
    let s = at_upkeep_of(
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[KROS_DEFENSE_CONTRACTOR, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    );
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let mine = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert_eq!(counters(&s, theirs, &CounterKind::shield()), 1);
    let s = resolve_top(&s);
    assert!(s.object(theirs).unwrap().tapped);
    assert!(s.has_keyword(theirs, Keyword::Trample));
    let combat = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(combat.has_keyword(theirs, Keyword::Trample));
    assert!(try_declare_attack(&combat, P1, &[], P0).is_err(), "goaded");
}

/// Maestros Confluence: each of its modes.
#[test]
fn maestros_confluence_does_all_three() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK, MAESTROS_CONFLUENCE])
        .hand(P0, &[MAESTROS_CONFLUENCE])
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let grave = |c: &OracleId| obj(s.find_in_graveyard(P0, c).unwrap());
    let card = s.find_in_hand(P0, &MAESTROS_CONFLUENCE).unwrap();
    let three = |first| {
        let action = GameAction::cast(P0, card)
            .modes(vec![0, 1, 2])
            .targets(vec![first, obj(giant), Target::Player(P1)])
            .payment(Payment::from_pool());
        apply(&s, action.build(), &ApplyFlags::NONE)
    };
    assert!(three(grave(&MAESTROS_CONFLUENCE)).is_err(), "multicolored");
    let s = resolve_top(&three(grave(&SHOCK)).unwrap());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. })) && s.turn.active_player == P1
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "goaded");
}

/// Parnesse: an opponent's spell aimed at you or yours costs 4 life more, and
/// an opponent may copy the spell you copy.
#[test]
fn parnesse_taxes_and_shares() {
    let s = plenty(Scenario::new(), P1)
        .battlefield(P0, &[PARNESSE_THE_SUBTLE_BRUSH, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let aimed = |t| cast(&s, P1, &SHOCK, vec![t], Payment::from_pool());
    assert_eq!(aimed(obj(bf(&s, P1, &HILL_GIANT))).stack.len(), 1);
    for target in [Target::Player(P0), obj(bf(&s, P0, &GRIZZLY_BEARS))] {
        let s = aimed(target);
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        let paid = pay(&s, P1, Some(Payment::default()));
        assert_eq!((paid.player(P1).life, paid.stack.len()), (16, 1));
        assert!(pay(&s, P1, None).stack.is_empty(), "countered");
    }

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PARNESSE_THE_SUBTLE_BRUSH])
        .hand(P0, &[SHOCK, TWINCAST])
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = vec![obj(spell_at(&s, 0))];
    let s = resolve_top(&cast(&s, P0, &TWINCAST, shock, Payment::from_pool()));
    // The copy's target, then the one of Parnesse's ability.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let mut s = option(&s, P1, 1);
    if s.pending.is_some() {
        s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    }
    // That copy is an opponent's spell aimed at P0: 4 life more.
    let s = pay(&resolve_top(&s), P1, Some(Payment::default()));
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 12));
}

/// The Beamtown Bullies: only on the opponent's turn; the creature is theirs,
/// hasty and goaded, and exiled at the end step.
#[test]
fn the_beamtown_bullies_lend_a_creature() {
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[THE_BEAMTOWN_BULLIES])
            .graveyard(P0, &[HILL_GIANT, ISAMARU_HOUND_OF_KONDA])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let used = |s: &GameState, c: &OracleId| {
        let card = obj(s.find_in_graveyard(P0, c).unwrap());
        let to = vec![Target::Player(P1), card];
        use_ability(s, P0, &THE_BEAMTOWN_BULLIES, "Target opponent", to)
    };
    assert!(used(&board(P0), &HILL_GIANT).is_err(), "not their turn");
    let s = act(&board(P1), GameAction::pass(P1));
    assert!(used(&s, &ISAMARU_HOUND_OF_KONDA).is_err(), "legendary");
    let s = resolve_top(&used(&s, &HILL_GIANT).unwrap());
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let combat = to_declare_attackers(&s);
    assert!(try_declare_attack(&combat, P1, &[], P0).is_err(), "goaded");
    let s = attack(&combat, P1, &[giant], P0);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.object(exiled(&s, &HILL_GIANT)).unwrap().owner, P0);
}

/// Vazi, Keen Negotiator: Treasures for those you created this turn, sold
/// ones too; a counter and a card when an opponent spends a Treasure's mana
/// on a spell or an ability.
#[test]
fn vazi_deals_in_treasures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VAZI_KEEN_NEGOTIATOR])
        .hand(P0, &[GOLD_RUSH, GOLD_RUSH])
        .hand(P1, &[SHOCK, LLANOWAR_ELVES])
        .battlefield(P1, &[HEDRON_ARCHIVE, FOREST, SHIVAN_DRAGON])
        .unknown_library(P0, 9)
        .build();
    let s = play(&s, P0, &GOLD_RUSH, vec![]);
    let treasure = named_on(&s, P0, "Treasure")[0];
    let s = activate_for_mana(&s, P0, treasure, 0, Payment::default(), ManaType::Red).unwrap();
    let s = play(&s, P0, &GOLD_RUSH, vec![]);
    let s = resolve_top(
        &use_ability(
            &s,
            P0,
            &VAZI_KEEN_NEGOTIATOR,
            "creates X",
            vec![Target::Player(P1)],
        )
        .unwrap(),
    );
    let theirs = named_on(&s, P1, "Treasure");
    assert_eq!(theirs.len(), 2, "the sacrificed one counts");
    let s = act(&s, GameAction::pass(P0));
    let with_treasure = |kind| Payment {
        mana_sources: vec![ManaSource::new(theirs[0], 0, Some(kind))],
        ..Payment::default()
    };
    let vazi = bf(&s, P0, &VAZI_KEEN_NEGOTIATOR);
    let bolted = |paid| try_cast(&s, P1, &SHOCK, vec![Target::Player(P0)], paid).unwrap();
    let hand = s.player(P0).hand.len();
    let s2 = resolve_top(&choose_targets(
        &bolted(with_treasure(ManaType::Red)),
        P0,
        vec![obj(vazi)],
    ));
    assert_eq!(plus_ones(&s2, vazi), 1);
    assert_eq!(s2.player(P0).hand.len(), hand + 1);
    // Firebreathing paid with a Treasure, then with nothing of the kind.
    let breathe = |paid| {
        let dragon = bf(&s, P1, &SHIVAN_DRAGON);
        let i = ability_index(&s, dragon, "+1/+0");
        activate(&s, P1, dragon, i, vec![], paid).unwrap()
    };
    let s3 = breathe(with_treasure(ManaType::Red));
    assert!(matches!(s3.pending, Some(Decision::TriggerTargets { .. })));
}

/// Henzie: were every spell a commander, blitz costs {1} less for each cast
/// from the command zone, and nothing else does.
#[test]
fn henzie_makes_blitz_cheaper_for_each_commander_cast() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&HENZIE_TOOLBOX_TORRE))
        .card_in_command_zone(P0, test_commander())
        .card_in_command_zone(P0, test_commander())
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 9)
        .build();
    let cost = |s: &GameState, alternative| {
        let paid = Payment {
            alternative,
            ..Payment::from_pool()
        };
        let after = try_cast(s, P0, &HILL_GIANT, vec![], paid).unwrap();
        9 - after.player(P0).mana_pool.total()
    };
    let blitz = Some(AlternativeCost::Blitz);
    assert_eq!(cost(&s, blitz), 4);
    let s = cast_test_commanders(&s, P0, 2);
    assert_eq!((cost(&s, blitz), cost(&s, None)), (2, 4));
}
