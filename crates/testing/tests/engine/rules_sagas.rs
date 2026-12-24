//! Saga cards (rule 715): lore counters, chapter abilities and the
//! sacrifice after the final chapter. Test Sagas whose chapters gain life
//! show which chapters triggered.

use crate::common::*;

use mtg_engine::*;

/// A Saga "I — You gain 1 life. II, III — You gain 10 life."
fn test_saga() -> CardDefinition {
    CardDefinition::saga(OracleId::new("test-saga"), "Test Saga", "{0}")
        .with_ability(Ability::chapter(&[1], vec![], Effect::gain_life(1)))
        .with_ability(Ability::chapter(&[2, 3], vec![], Effect::gain_life(10)))
}

fn lore(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::lore())
}

fn saga_on_battlefield(s: &GameState) -> Option<ObjectId> {
    s.permanents()
        .find(|o| o.card.name == "Test Saga")
        .map(|o| o.id)
}

/// Rules 715.3 / 715.3a / 715.2 / 715.2a / 715.2b / 122.6 / 107.15 / 107.15a: a Saga tracks its
/// progress with lore counters; its chapter symbols ("I", "II, III") are
/// triggered chapter abilities. It enters with a lore counter, a
/// replacement effect, and those counters count as being put on it, so its
/// chapter I triggers as it enters.
#[test]
fn a_saga_enters_with_a_lore_counter_and_its_first_chapter_triggers() {
    let s = Scenario::new().card_in_hand(P0, test_saga()).build();
    let card = s.find_in_hand_named(P0, "Test Saga").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let saga = saga_on_battlefield(&s).unwrap();
    assert_eq!(lore(&s, saga), 1);
    assert_eq!(s.stack.len(), 1, "chapter I triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert!(
        saga_on_battlefield(&s).is_some(),
        "not past its final chapter"
    );
}

/// Rules 715.3c / 505.4 / 703.4f: as its controller's precombat main phase
/// begins, a lore counter goes on each Saga they control, without the
/// stack; the chapter it reaches triggers. The postcombat main phase and
/// the opponent's precombat main phase add none.
#[test]
fn a_lore_counter_is_added_as_the_precombat_main_phase_begins() {
    let mut g = Game::from(
        Scenario::new()
            .permanent(P0, test_saga())
            .permanent(P1, test_saga())
            .step(Step::Draw),
    );
    let mine =
        g.s.permanents()
            .find(|o| o.controller == P0 && o.card.name == "Test Saga")
            .unwrap()
            .id;
    let theirs =
        g.s.permanents()
            .find(|o| o.controller == P1 && o.card.name == "Test Saga")
            .unwrap()
            .id;
    assert_eq!(
        lore(&g.s, mine),
        1,
        "a scenario Saga has the counter it enters with"
    );
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::PrecombatMain);
    assert_eq!(lore(&g.s, mine), 2);
    assert_eq!(lore(&g.s, theirs), 1, "only the active player's Sagas");
    assert_eq!(g.s.stack.len(), 1, "chapter II triggered");
    g.resolve_top();
    assert_eq!(g.life(P0), 30);
    g.advance_to(1, Step::PostcombatMain);
    assert_eq!(lore(&g.s, mine), 2, "none in the postcombat main phase");
}

/// Rules 715.2c / 107.15a / 107.15b: "II, III —" is one chapter ability per numeral,
/// so two lore counters put on at once from one trigger it twice.
#[test]
fn a_chapter_with_several_numerals_triggers_for_each_numeral_crossed() {
    let lore_bomb = CardDefinition::instant(OracleId::new("test-lore"), "Test Lore", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::lore(),
            count: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .permanent(P0, test_saga())
        .card_in_hand(P0, lore_bomb)
        .build();
    let saga = saga_on_battlefield(&s).unwrap();
    let card = s.find_in_hand_named(P0, "Test Lore").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(saga)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(lore(&s, saga), 3);
    assert_eq!(s.stack.len(), 2, "II and III each triggered once");
    // Rule 715.4: not sacrificed while its chapter abilities wait.
    assert!(saga_on_battlefield(&s).is_some());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 40);
    // Rules 715.4 / 704.5s: then it's sacrificed.
    assert!(saga_on_battlefield(&s).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 2, "the Saga and the instant");
}

/// Rules 715.2e / 715.4 / 704.5s: a Saga whose final chapter (III, its
/// greatest chapter number) has triggered stays on
/// the battlefield until that ability has left the stack, then its
/// controller sacrifices it; one already at its final chapter number with
/// nothing on the stack is sacrificed at once.
#[test]
fn a_saga_is_sacrificed_after_its_final_chapter_leaves_the_stack() {
    let mut g = Game::from(
        Scenario::new()
            .permanent(P0, test_saga())
            .counters(P0, &OracleId::new("test-saga"), CounterKind::lore(), 1)
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    let saga = saga_on_battlefield(&g.s).expect("still there while chapter III waits");
    assert_eq!(lore(&g.s, saga), 3);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert_eq!(g.life(P0), 30);
    assert!(saga_on_battlefield(&g.s).is_none());
    assert_eq!(g.s.player(P0).graveyard.len(), 1);

    // Already at its final chapter number, with no chapter ability waiting.
    let s = Scenario::new()
        .permanent(P0, test_saga())
        .counters(P0, &OracleId::new("test-saga"), CounterKind::lore(), 2)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(saga_on_battlefield(&s).is_none());
    assert_eq!(s.player(P0).life, 20, "no chapter triggered");
}

/// Rules 715.2d / 715.3c / 715.4: a Saga with no chapter abilities (final
/// chapter number 0) gets no lore counter as the main phase begins and
/// isn't sacrificed.
#[test]
fn a_saga_without_chapter_abilities_gets_no_lore_and_stays() {
    let blank = CardDefinition::saga(OracleId::new("test-blank"), "Blank Saga", "{0}");
    let mut g = Game::from(Scenario::new().permanent(P0, blank).step(Step::Draw));
    g.pass();
    g.pass();
    assert_eq!(g.s.turn.step, Step::PrecombatMain);
    let saga =
        g.s.permanents()
            .find(|o| o.card.name == "Blank Saga")
            .expect("not sacrificed")
            .id;
    assert_eq!(lore(&g.s, saga), 1, "only the one it entered with");
}

/// A read-ahead Saga "I — You gain 1 life. II — You gain 10 life. III —
/// You gain 100 life."
fn read_ahead_saga() -> CardDefinition {
    CardDefinition::saga(OracleId::new("test-read-ahead"), "Read Ahead Saga", "{0}")
        .with_ability(Ability::read_ahead())
        .with_ability(Ability::chapter(&[1], vec![], Effect::gain_life(1)))
        .with_ability(Ability::chapter(&[2], vec![], Effect::gain_life(10)))
        .with_ability(Ability::chapter(&[3], vec![], Effect::gain_life(100)))
}

fn read_ahead_on_battlefield(s: &GameState) -> Option<ObjectId> {
    s.permanents()
        .find(|o| o.card.name == "Read Ahead Saga")
        .map(|o| o.id)
}

/// "Put N lore counters on target permanent."
fn lore_bomb(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-lore"), "Test Lore", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::lore(),
            count: Amount::Fixed(n),
        },
    )
}

/// Casts "Test Lore" at the read-ahead Saga and resolves it.
fn add_lore(s: &GameState) -> GameState {
    let saga = read_ahead_on_battlefield(s).unwrap();
    let card = s.find_in_hand_named(P0, "Test Lore").unwrap();
    resolve_top(
        &cast_from(
            s,
            P0,
            card,
            vec![Target::Object(saga)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Casts the read-ahead Saga and lets it resolve, up to its entering choice.
fn cast_read_ahead(extra: Option<CardDefinition>) -> GameState {
    let mut scenario = Scenario::new().card_in_hand(P0, read_ahead_saga());
    if let Some(card) = extra {
        scenario = scenario.card_in_hand(P0, card);
    }
    let s = scenario.build();
    let card = s.find_in_hand_named(P0, "Read Ahead Saga").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Rules 702.155 / 702.155b / 715.3b / 614.12a: as a Saga with read ahead enters,
/// its controller chooses a number from one to its final chapter number
/// (asked as an "as this enters" number choice).
#[test]
fn read_ahead_asks_for_a_chapter_from_one_to_the_final_chapter() {
    let s = cast_read_ahead(None);
    match &s.pending {
        Some(Decision::EnterChoice { player, kind, .. }) => {
            assert_eq!(*player, P0);
            assert_eq!(
                *kind,
                EnterChoiceKind::Number {
                    min: 1,
                    max: Some(3),
                }
            );
        }
        other => panic!("expected the read ahead choice, got {other:?}"),
    }
    // The engine words the choice, with what the number does.
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    assert_eq!(
        words.text,
        "Choose a number from 1 to 3 for Read Ahead Saga"
    );
    assert_eq!(
        words.detail.as_deref(),
        Some(
            "It enters with that many lore counters; chapters below that number don't trigger this turn."
        )
    );
    for bad in [0, 4] {
        assert!(
            apply(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: bad
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{bad} isn't a chapter"
        );
    }
}

/// Rules 702.155a-b / 715.3b: it enters with the chosen number of lore
/// counters (instead of 715.3a's one), and of the chapters those counters
/// cross only the chosen one triggers the turn it entered.
#[test]
fn read_ahead_enters_with_the_chosen_lore_counters_and_skips_lower_chapters() {
    for (chosen, life) in [(1, 21), (2, 30), (3, 120)] {
        let s = option(&cast_read_ahead(None), P0, chosen);
        let saga = read_ahead_on_battlefield(&s).unwrap();
        assert_eq!(lore(&s, saga), chosen as u32, "chose {chosen}");
        assert_eq!(s.stack.len(), 1, "chose {chosen}: one chapter triggered");
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, life, "chose {chosen}");
        // Rules 715.4 / 704.5s: sacrificed after its final chapter.
        assert_eq!(read_ahead_on_battlefield(&s).is_none(), chosen == 3);
    }
}

/// Rule 702.155a: the turn it entered, a chapter ability triggers only if
/// the Saga then has exactly that chapter's number of lore counters: from
/// II, one more lore counter that turn triggers III; from I, two more skip
/// II and trigger III; from II, two more (four) trigger nothing.
#[test]
fn read_ahead_triggers_a_chapter_the_turn_it_entered_only_at_exactly_its_number() {
    for (chosen, added, triggered, life) in [(2, 1, 1, 130), (1, 2, 1, 121), (2, 2, 0, 30)] {
        let s = resolve_top(&option(
            &cast_read_ahead(Some(lore_bomb(added))),
            P0,
            chosen,
        ));
        assert_eq!(s.player(P0).life, 20 + [0, 1, 10][chosen]);
        let s = add_lore(&s);
        assert_eq!(s.stack.len(), triggered, "chose {chosen}, added {added}");
        let s = (0..triggered).fold(s, |s, _| resolve_top(&s));
        assert_eq!(s.player(P0).life, life, "chose {chosen}, added {added}");
    }
}

/// Rule 702.155a limits only the turn it entered: on a later turn, lore
/// counters trigger every chapter they cross (715.2b), as for any Saga.
#[test]
fn read_ahead_chapters_trigger_normally_after_the_turn_it_entered() {
    let s = Scenario::new()
        .permanent(P0, read_ahead_saga())
        .card_in_hand(P0, lore_bomb(2))
        .turn(2)
        .build();
    let saga = read_ahead_on_battlefield(&s).unwrap();
    assert_eq!(lore(&s, saga), 1, "a scenario Saga has one lore counter");
    let s = add_lore(&s);
    assert_eq!(s.stack.len(), 2, "II and III both triggered");
}

/// Rules 715.2 / 715.2d: "whenever the final chapter ability of a Saga you
/// control triggers": the chapter ability with the greatest number, and
/// neither the others nor a Saga's other abilities.
#[test]
fn the_final_chapter_ability_triggering_is_noticed() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityTriggered)
                    .source(ObjectFilter::permanent().subtype("Saga").you_control())
                    .with(EventPredicate::FinalChapter),
            ),
            vec![],
            Effect::gain_life(100),
        ));
    let saga = |chapters: &[&[u32]]| {
        let saga = CardDefinition::saga(OracleId::new("test-saga"), "Test Saga", "{0}");
        chapters.iter().fold(saga, |saga, n| {
            saga.with_ability(Ability::chapter(n, vec![], Effect::gain_life(1)))
        })
    };
    let at = |lore: u32, chapters: &[&[u32]]| {
        let s = Scenario::new()
            .turn(2)
            .step(Step::Draw)
            .permanent(P0, watcher.clone())
            .permanent(P0, saga(chapters))
            .counters(P0, &OracleId::new("test-saga"), CounterKind::lore(), lore)
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
        resolve_stack(&s).player(P0).life
    };
    // A Scenario's Saga has its first counter; the turn adds one more.
    let each: [&[u32]; 3] = [&[1], &[2], &[3]];
    assert_eq!(at(0, &each), 21, "chapter II");
    assert_eq!(at(1, &each), 121, "chapter III");
    // Rule 715.2c: "II, III" is an ability for each, so II isn't the final one.
    assert_eq!(at(0, &[&[1], &[2, 3]]), 21);
    assert_eq!(at(1, &[&[1], &[2, 3]]), 121);
}

/// "Whenever the final chapter ability of a Saga you control resolves, you
/// gain life equal to that Saga's mana value."
fn chapter_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::final_chapter_resolves(
                ObjectFilter::permanent().subtype("Saga").you_control(),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        ),
    )
}

/// Rules 715.2c-d: "whenever the final chapter ability of a Saga you control
/// resolves": the one with the greatest number ("II, III" is an ability for
/// each), once it's done and off the stack, about the Saga as it last was;
/// not the opponent's, nor one that's countered.
#[test]
fn the_final_chapter_ability_resolving_is_noticed() {
    let saga = |last: Effect| {
        CardDefinition::saga(OracleId::new("test-hundred"), "Hundred Saga", "{100}")
            .with_ability(Ability::chapter(&[1], vec![], Effect::gain_life(1)))
            .with_ability(Ability::chapter(&[2, 3], vec![], last))
    };
    // P0's turn 3 begins with the Saga's `lore`+1 counters.
    let main = |owner: PlayerId, lore: u32, last: Effect| {
        let s = Scenario::new()
            .turn(3)
            .step(Step::Draw)
            .permanent(P0, chapter_watcher())
            .permanent(owner, saga(last))
            .counters(
                owner,
                &OracleId::new("test-hundred"),
                CounterKind::lore(),
                lore,
            )
            .active_player(owner)
            .unknown_library(owner, 3)
            .build();
        advance_until(&s, |s| s.turn.step == Step::PrecombatMain)
    };
    let ten = || Effect::gain_life(10);
    let life = |s: &GameState| s.player(P0).life;
    assert_eq!(life(&resolve_stack(&main(P0, 0, ten()))), 30, "chapter II");
    let third = main(P0, 1, ten());
    let done = resolve_top(&third);
    assert_eq!(life(&done), 30);
    // Rule 715.4: the Saga is sacrificed before the ability goes on the stack.
    assert!(done.permanents().all(|o| o.card.name != "Hundred Saga"));
    assert_eq!(done.stack.len(), 1);
    assert_eq!(life(&resolve_top(&done)), 130);
    // One that has its own Saga exiled.
    let gone = main(P0, 1, Effect::exile(Objects::This));
    assert_eq!(life(&resolve_stack(&gone)), 120);
    // The opponent's.
    assert_eq!(life(&resolve_stack(&main(P1, 1, ten()))), 20);
    // Countered.
    let stifle = CardDefinition::instant(OracleId::new("test-stifle"), "Test Stifle", "{0}")
        .spell(vec![TargetSpec::stack_ability()], Effect::counter(0));
    let s = Scenario::new().card_in_hand(P0, stifle).add_to(&third);
    let card = s.find_in_hand_named(P0, "Test Stifle").unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(ability)],
        Payment::default(),
    );
    assert_eq!(life(&resolve_stack(&s.unwrap())), 20);
}
