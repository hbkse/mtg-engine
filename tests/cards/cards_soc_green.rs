//! Behaviour tests for the green Secrets of Strixhaven Commander (SOC)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    // Rule 111.4: a token given no name is called its subtypes and "Token".
    let token = format!("{name} Token");
    s.permanents()
        .filter(|o| {
            o.controller == p && o.card.is_token && (o.card.name == name || o.card.name == token)
        })
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn blaze(s: &GameState, x: u32) -> GameState {
    cast_x(
        s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        x,
        Payment::from_pool(),
    )
}

fn pest(name: &str, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", &["Pest"], 1, toughness)
}

#[test]
fn feral_appetite_attacking_pests() {
    let s = Scenario::new()
        .battlefield(P0, &[FERAL_APPETITE, SAVANNAH_LIONS])
        .permanent(P0, pest("Attacker", 1))
        .permanent(P0, pest("Homebody", 1))
        .permanent(P1, pest("Theirs", 1))
        .step(Step::DeclareAttackers)
        .build();
    let named = |p, name| s.find_on_battlefield_named(p, name).unwrap();
    let (attacker, home) = (named(P0, "Attacker"), named(P0, "Homebody"));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(pt(&s, attacker), (1, 1), "not attacking yet");
    let s = attack(&s, P0, &[attacker, lions], P1);
    assert_eq!(pt(&s, attacker), (2, 1));
    assert!(s.has_keyword(attacker, Keyword::Deathtouch));
    assert_eq!(pt(&s, lions), (2, 1), "no Pest");
    for other in [home, named(P1, "Theirs")] {
        assert_eq!(pt(&s, other), (1, 1));
        assert!(!s.has_keyword(other, Keyword::Deathtouch));
    }
}

#[test]
fn feral_appetite_exiles_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[FERAL_APPETITE])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let exile = |s: &GameState, p, card: &OracleId| {
        let card = Target::Object(s.find_in_graveyard(p, card).unwrap());
        resolve_top(&use_ability(s, P0, &FERAL_APPETITE, "Exile target", vec![card]).unwrap())
    };
    let s = exile(&s, P0, &SHOCK);
    exiled(&s, &SHOCK);
    assert!(tokens_named(&s, P0, "Pest").is_empty());
    let s = exile(&s, P1, &BEAR_CUB);
    exiled(&s, &BEAR_CUB);
    let pests = tokens_named(&s, P0, "Pest");
    assert_eq!(pests.len(), 1);
    // "When this token dies, you gain 1 life."
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(pests[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
}

/// Kinetic Ooze cast for X and resolved, its trigger's targets being chosen.
fn ooze(scenario: Scenario, x: u32) -> GameState {
    let s = scenario
        .hand(P0, &[KINETIC_OOZE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, x + 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &KINETIC_OOZE,
        vec![],
        x,
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bf(&s, P0, &KINETIC_OOZE)), x);
    s
}

fn try_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

#[test]
fn kinetic_ooze_destroys_by_x_and_draws_at_five() {
    // Mana value 4 with X = 4: destroyed, no card.
    let with = || Scenario::new().battlefield(P1, &[ROD_OF_RUIN]);
    let s = ooze(with(), 4);
    let rod = Target::Object(bf(&s, P1, &ROD_OF_RUIN));
    let s = resolve_top(&try_targets(&s, vec![rod]).unwrap());
    assert!(s.find_on_battlefield(P1, &ROD_OF_RUIN).is_none());
    assert!(s.player(P0).hand.is_empty());

    // X = 3: too expensive, so there's nothing to target.
    let s = ooze(with(), 3);
    assert!(s.pending.is_none());
    let s = resolve_top(&s);
    bf(&s, P1, &ROD_OF_RUIN);
    assert!(s.player(P0).hand.is_empty());

    // X = 5 with no target: a card.
    let s = ooze(with(), 5);
    let s = resolve_top(&try_targets(&s, vec![Target::Unchosen]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    bf(&s, P1, &ROD_OF_RUIN);
}

#[test]
fn kinetic_ooze_doubles_counters_at_ten() {
    let with = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
    };
    let counts = |x| {
        let s = ooze(with(), x);
        let me = bf(&s, P0, &KINETIC_OOZE);
        let bear = bf(&s, P0, &BEAR_CUB);
        let lions = bf(&s, P0, &SAVANNAH_LIONS);
        let angel = bf(&s, P1, &SERRA_ANGEL);
        // "Other": not the Ooze itself.
        assert!(try_targets(&s, vec![Target::Unchosen, Target::Object(me)]).is_err());
        // Any number, whatever X is.
        let s = try_targets(
            &s,
            vec![
                Target::Unchosen,
                Target::Object(bear),
                Target::Object(lions),
                Target::Object(angel),
            ],
        )
        .unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).hand.len(), 1);
        [me, bear, lions, angel].map(|id| plus_counters(&s, id))
    };
    assert_eq!(counts(9), [9, 3, 0, 1]);
    assert_eq!(counts(10), [10, 6, 0, 2]);
}

#[test]
fn lattice_library_enters() {
    let s = Scenario::new()
        .hand(P0, &[LATTICE_LIBRARY, BLAZE])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LATTICE_LIBRARY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let library = bf(&s, P0, &LATTICE_LIBRARY);
    let study = CounterKind::Named("study".into());
    assert_eq!(s.object(library).unwrap().counter(&study), 3);
    let s = resolve_stack(&s);
    let fractals = tokens_named(&s, P0, "Fractal");
    assert_eq!(fractals.len(), 1);
    assert_eq!(pt(&s, fractals[0]), (3, 3));
    // Lattice Library itself was the turn's first spell with {X}.
    assert_eq!(blaze(&s, 1).stack.len(), 1);
}

#[test]
fn lattice_library_first_x_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LATTICE_LIBRARY])
        .counters(P0, &LATTICE_LIBRARY, CounterKind::Named("study".into()), 2)
        .hand(P0, &[BLAZE, BLAZE, SHOCK])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::Red, 7)
        .mana(P1, ManaType::White, 2)
        .build();
    // A spell without {X} first doesn't matter.
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = blaze(&s, 1);
    assert_eq!(s.stack.len(), 2);
    let done = resolve_stack(&s);
    let fractals = tokens_named(&done, P0, "Fractal");
    assert_eq!(pt(&done, fractals[0]), (2, 2));
    assert_eq!(blaze(&done, 1).stack.len(), 1, "not the second");

    // Gone when the ability resolves: the counters it last had.
    let library = bf(&s, P0, &LATTICE_LIBRARY);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(library)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &LATTICE_LIBRARY).is_none());
    assert_eq!(pt(&s, tokens_named(&s, P0, "Fractal")[0]), (2, 2));
}

#[test]
fn nev_the_practical_dean() {
    let s = Scenario::new()
        .battlefield(P0, &[NEV_THE_PRACTICAL_DEAN, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::Named("study".into()), 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[BLAZE, BLAZE])
        .mana(P0, ManaType::Red, 9)
        .build();
    let nev = bf(&s, P0, &NEV_THE_PRACTICAL_DEAN);
    let trample = |s: &GameState, id| s.has_keyword(id, Keyword::Trample);
    // Any kind of counter; only your creatures, only those with counters.
    assert!(trample(&s, bf(&s, P0, &BEAR_CUB)));
    assert!(!trample(&s, bf(&s, P0, &SAVANNAH_LIONS)));
    assert!(!trample(&s, bf(&s, P1, &SERRA_ANGEL)));
    assert!(!trample(&s, nev));
    let s = resolve_top(&blaze(&s, 3));
    assert_eq!(plus_counters(&s, nev), 3);
    assert!(trample(&s, nev));
    let s = resolve_stack(&blaze(&resolve_top(&s), 2));
    assert_eq!(plus_counters(&s, nev), 3, "only the first");

    // A first one cast before Nev was on the battlefield.
    let s = Scenario::new()
        .hand(P0, &[BLAZE, BLAZE, NEV_THE_PRACTICAL_DEAN])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&blaze(&s, 1));
    let s = play(&s, P0, &NEV_THE_PRACTICAL_DEAN, vec![]);
    assert_eq!(blaze(&s, 1).stack.len(), 1);
}

#[test]
fn pest_rescuer_makes_a_pest_each_upkeep() {
    let with = |scenario: Scenario, p| at_upkeep_of(scenario.battlefield(P0, &[PEST_RESCUER]), p);
    // Each upkeep.
    for p in [P0, P1] {
        let s = with(Scenario::new(), p);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!(tokens_named(&s, P0, "Pest").len(), 1);
        // With one already: not again.
        let next = if p == P0 { P1 } else { P0 };
        let s = advance_until(&s, |s| {
            s.turn.active_player == next && s.turn.step == Step::Upkeep
        });
        assert!(s.stack.is_empty());
    }
    // A Pest that isn't a token, or isn't yours, doesn't stop it.
    let s = with(
        Scenario::new()
            .permanent(P0, pest("Card", 1))
            .permanent(P1, pest("Theirs", 1)),
        P0,
    );
    assert_eq!(s.stack.len(), 1);

    // Two of them: the second finds a Pest token as it resolves.
    let s = with(Scenario::new().battlefield(P0, &[PEST_RESCUER]), P0);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(tokens_named(&s, P0, "Pest").len(), 1);
}

#[test]
fn pest_rescuer_adds_one_life() {
    let life = |rescuers: usize, caster: PlayerId| {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &vec![PEST_RESCUER; rescuers])
            .hand(caster, &[ANGELS_MERCY])
            .mana(caster, ManaType::White, 4)
            .build();
        let s = play(&s, caster, &ANGELS_MERCY, vec![]);
        s.player(caster).life
    };
    assert_eq!(life(1, P0), 28);
    assert_eq!(life(2, P0), 29);
    assert_eq!(life(1, P1), 27, "only you");

    // Each lifelink creature is its own gain.
    let link = |name: &str| {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &["Test"], 1, 1)
            .with_keywords(&[Keyword::Lifelink])
    };
    let s = Scenario::new()
        .battlefield(P0, &[PEST_RESCUER])
        .permanent(P0, link("One"))
        .permanent(P0, link("Two"))
        .step(Step::DeclareAttackers)
        .build();
    let two = ["One", "Two"].map(|n| s.find_on_battlefield_named(P0, n).unwrap());
    let s = attack(&s, P0, &two, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn ribtruss_roaster() {
    let cast_devouring = |n: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .hand(P0, &[RIBTRUSS_ROASTER])
            .hand(P1, &[MURDER])
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
            .mana(P0, ManaType::Green, 5)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RIBTRUSS_ROASTER,
            vec![],
            Payment::from_pool(),
        ));
        let Some(Decision::EnterSacrificing { candidates, .. }) = s.pending.clone() else {
            panic!("{:?}", s.pending)
        };
        choose(&s, P0, candidates[..n].to_vec())
    };
    let s = cast_devouring(2);
    let roaster = bf(&s, P0, &RIBTRUSS_ROASTER);
    assert_eq!(pt(&s, roaster), (5, 5));
    let at_end = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&at_end);
    assert_eq!(tokens_named(&s, P0, "Pest").len(), 2);
    // Your end step only.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(tokens_named(&through_end_step(&s), P0, "Pest").len(), 2);

    // It died in response: the counters it last had.
    let s = act(&at_end, GameAction::pass(P0));
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Swamp")
        .map(|o| o.id)
        .collect();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(roaster)],
        Payment::tap(&swamps),
    );
    let s = resolve_stack(&s);
    assert!(s.object(roaster).is_none());
    assert_eq!(tokens_named(&s, P0, "Pest").len(), 2);

    // No counters: no tokens.
    let s = through_end_step(&cast_devouring(0));
    assert!(tokens_named(&s, P0, "Pest").is_empty());
}

#[test]
fn yavimaya_bloomsage() {
    let after = |counters| {
        let s = Scenario::new()
            .battlefield(P0, &[YAVIMAYA_BLOOMSAGE_CHANNEL, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, counters)
            .battlefield(P1, &[COLOSSAL_DREADMAW])
            .build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let theirs = Target::Object(bf(&s, P1, &COLOSSAL_DREADMAW));
        assert!(try_targets(&s, vec![theirs]).is_err());
        let bear = Target::Object(bf(&s, P0, &BEAR_CUB));
        let s = resolve_top(&choose_targets(&s, P0, vec![bear]));
        assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), counters + 1);
        is_prepared(&s, bf(&s, P0, &YAVIMAYA_BLOOMSAGE_CHANNEL))
    };
    assert!(!after(3), "power 6");
    assert!(after(4), "power 7, the new counter included");
}

#[test]
fn yavimaya_bloomsage_channel() {
    let s = Scenario::new()
        .battlefield(P0, &[YAVIMAYA_BLOOMSAGE_CHANNEL])
        .prepared(P0, &YAVIMAYA_BLOOMSAGE_CHANNEL)
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Green, 2)
        .life(P0, 2)
        .build();
    let sage = bf(&s, P0, &YAVIMAYA_BLOOMSAGE_CHANNEL);
    let s = cast_prepared(&s, P0, sage, vec![], Payment::from_pool()).unwrap();
    assert!(!is_prepared(&s, sage));
    let s = resolve_top(&s);
    let channel = *s.command.last().unwrap();
    let mana = |s: &GameState| activate(s, P0, channel, 0, vec![], Payment::default());
    let s = mana(&s).unwrap();
    assert_eq!(s.player(P0).life, 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = play(&s, P0, &SOL_RING, vec![]);
    bf(&s, P0, &SOL_RING);
}
