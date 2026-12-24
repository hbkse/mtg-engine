//! The untap step (rule 502.3): the active player determines which
//! permanents they control untap, when effects give them a choice ("you
//! may choose not to untap", "can't untap more than N", "can untap only
//! permanents of the chosen type"), with `Decision::UntapStep`; no player
//! gets priority meanwhile (502.4).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn artifact_with(name: &str, st: StaticAbility) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}")
        .with_ability(Ability::Static(st))
}

/// Advances from the opponent's end step to P0's untap step decision.
fn to_untap_decision(s: &GameState) -> GameState {
    advance_until(s, |s| matches!(s.pending, Some(Decision::UntapStep { .. })))
}

fn opponents_end_step() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn rejected(s: &GameState, objects: Vec<ObjectId>) -> bool {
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

/// Rule 502.3: "you may choose not to untap this artifact during your
/// untap step": the active player chooses; everything else untaps.
#[test]
fn a_permanent_its_controller_may_choose_not_to_untap() {
    let s = opponents_end_step()
        .permanent_tapped(
            P0,
            artifact_with("Vault", StaticAbility::MayChooseNotToUntap),
        )
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let vault = s.find_on_battlefield_named(P0, "Vault").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = to_untap_decision(&s);
    assert_eq!(s.turn.step, Step::Untap);
    assert_eq!(s.priority, None, "rule 502.4: no priority");
    assert!(rejected(&s, vec![]), "the Forest has to untap");
    let kept = choose(&s, P0, vec![forest]);
    assert!(tapped(&kept, vault));
    assert!(!tapped(&kept, forest));
    assert_eq!(kept.turn.step, Step::Upkeep, "the turn goes on");
    let both = choose(&s, P0, vec![forest, vault]);
    assert!(!tapped(&both, vault));
}

/// Rule 502.3: with nothing to choose (the permanent is untapped), the
/// untap step asks nothing.
#[test]
fn no_choice_without_a_tapped_permanent_to_choose_about() {
    let s = opponents_end_step()
        .permanent(
            P0,
            artifact_with("Vault", StaticAbility::MayChooseNotToUntap),
        )
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!tapped(&s, forest));
}

/// Rule 502.3: "players can't untap more than one land during their untap
/// steps": the active player chooses which one, and one untaps.
#[test]
fn players_cant_untap_more_than_one_land() {
    let s = opponents_end_step()
        .permanent(
            P1,
            artifact_with(
                "Orb",
                StaticAbility::UntapLimit {
                    who: Who::Any,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    max: 1,
                },
            ),
        )
        .battlefield_tapped(P0, &[FOREST, FOREST, FOREST, BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_untap_decision(&s);
    assert!(rejected(&s, vec![bear]), "one land has to untap");
    assert!(rejected(&s, vec![bear, forests[0], forests[1]]), "only one");
    assert!(rejected(&s, vec![forests[0]]), "the creature untaps");
    let s = choose(&s, P0, vec![bear, forests[1]]);
    assert!(!tapped(&s, forests[1]));
    assert!(tapped(&s, forests[0]) && tapped(&s, forests[2]));
    assert!(!tapped(&s, bear));
}

/// Rule 502.3: "each player chooses artifact, creature, or land during their
/// untap step. That player can untap only permanents of the chosen type".
#[test]
fn untapping_only_permanents_of_a_chosen_type() {
    let s = opponents_end_step()
        .permanent(
            P1,
            artifact_with(
                "Matrix",
                StaticAbility::UntapOnlyChosenType {
                    who: Who::Any,
                    types: vec![CardType::Artifact, CardType::Creature, CardType::Land],
                },
            ),
        )
        .battlefield_tapped(P0, &[FOREST, FOREST, BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = to_untap_decision(&s);
    assert!(rejected(&s, vec![bear, forests[0], forests[1]]), "one type");
    assert!(rejected(&s, vec![forests[0]]), "every land untaps");
    let lands = choose(&s, P0, forests.clone());
    assert!(!tapped(&lands, forests[0]) && !tapped(&lands, forests[1]));
    assert!(tapped(&lands, bear));
    // Choosing artifact untaps nothing here.
    let none = choose(&s, P0, vec![]);
    assert!(tapped(&none, bear) && tapped(&none, forests[0]));
}

/// "X is the number of untapped lands they controlled at the beginning of
/// this turn" (Power Surge): rules 500.1 / 502.3 / 608.2h — the game
/// records, as each turn begins (before its untap step), the permanents
/// then untapped and who controlled them (`GameEvent::UntappedAsTurnBegan`),
/// so a land untapped then counts even after it's destroyed, and one
/// untapped by the untap step doesn't.
#[test]
fn untapped_lands_at_the_beginning_of_the_turn_are_recorded() {
    let surge = CardDefinition::enchantment(OracleId::new("test-surge"), "Surge", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::UntappedAsTurnBegan)
                            .object(ObjectFilter::permanent().with_type(CardType::Land))
                            .with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
                        window: Window::ThisTurn,
                    },
                },
            )
            .with_text("Surge deals X damage to that player."),
        );
    let breaker =
        CardDefinition::instant(OracleId::new("test-land-breaker"), "Land Breaker", "{0}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = opponents_end_step()
        .permanent(P1, surge)
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield_tapped(P0, &[ISLAND])
        .card_in_hand(P0, breaker)
        .build();
    // P0's upkeep: the trigger waits on the stack; P0 destroys a Forest.
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.find_in_hand_named(P0, "Land Breaker").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).life,
        18,
        "both Forests were untapped as the turn began; the Island wasn't"
    );
}

/// "As long as this is [tapped / untapped], permanents can't become
/// untapped."
fn warden(name: &str, while_tapped: bool) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(while_tapped),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::permanent(),
                restriction: Restriction::CantBecomeUntapped,
            },
        ),
    )
}

fn free_instant(effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-free-instant"), "Twiddle All", "{0}")
        .spell(vec![], effect)
}

/// Rules 502.3 / 701.26b: permanents untap simultaneously, so none of them
/// stops another by having untapped first: in the untap step and as a spell
/// resolves.
#[test]
fn permanents_untap_simultaneously() {
    let with = |sc: Scenario| {
        sc.permanent_tapped(P0, warden("Warden", false))
            .battlefield_tapped(P0, &[FOREST])
    };
    let all_untapped = |s: &GameState| s.permanents().all(|o| !o.tapped);
    let s = with(opponents_end_step()).build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(all_untapped(&s));
    let all = Objects::Matching(ObjectFilter::permanent());
    let s = with(Scenario::new())
        .card_in_hand(P0, free_instant(Effect::Untap(all)))
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(all_untapped(&s));
}

/// "Simultaneously untap all tapped permanents and tap all untapped ones":
/// what taps can't stop the rest from untapping.
#[test]
fn some_tap_while_others_untap() {
    let tapped_ones = |t| Objects::Matching(ObjectFilter::permanent().tapped(t));
    let s = Scenario::new()
        .permanent(P0, warden("Warden", true))
        .battlefield_tapped(P0, &[FOREST])
        .card_in_hand(
            P0,
            free_instant(Effect::TapAndUntap {
                tap: tapped_ones(false),
                untap: tapped_ones(true),
            }),
        )
        .build();
    let warden = s.find_on_battlefield_named(P0, "Warden").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(tapped(&s, warden));
    assert!(!tapped(&s, forest));
}

fn wind() -> CounterKind {
    CounterKind::Named("charge".into())
}

/// "If a permanent with a charge counter on it would untap during its
/// controller's untap step, remove all charge counters from it instead."
fn winds() -> CardDefinition {
    artifact_with(
        "Winds",
        StaticAbility::Replace {
            event: ProposedEvent::UntapsInUntapStep {
                what: ObjectFilter::permanent().with_counter(wind()),
            },
            instead: Instead::Effect(Box::new(Effect::RemoveCounters {
                from: Objects::Triggering,
                counter: wind(),
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Counters(wind()),
                },
            })),
        },
    )
}

fn put(s: &mut GameState, id: ObjectId, kind: CounterKind, n: u32) {
    s.object_mut(id).unwrap().counters.insert(kind, n);
}

/// P0 casts the named spell with these targets, and it resolves.
fn cast_at(s: &GameState, name: &str, targets: &[ObjectId]) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    let targets = targets.iter().map(|id| Target::Object(*id)).collect();
    resolve_top(&cast_from(s, P0, card, targets, Payment::from_pool()).unwrap())
}

fn next_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep)
}

/// Rules 502.3 / 614.1a: "if [it] would untap during its controller's untap
/// step, [effect] instead": it stays tapped and the effect happens; what the
/// effect isn't about untaps, and so does what a spell untaps.
#[test]
fn untapping_in_the_untap_step_replaced() {
    let untap = CardDefinition::instant(OracleId::new("test-untap"), "Test Untap", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Untap(Objects::Target(0)),
    );
    let mut s = opponents_end_step()
        .permanent(P1, winds())
        .card_in_hand(P0, untap)
        .battlefield_tapped(P0, &[FOREST, BEAR_CUB])
        .battlefield_tapped(P1, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    put(&mut s, forest, wind(), 3);
    put(&mut s, theirs, wind(), 1);
    let after = next_upkeep(&s);
    assert!(tapped(&after, forest));
    assert_eq!(after.object(forest).unwrap().counter(&wind()), 0);
    assert!(!tapped(&after, bear));
    assert_eq!(
        after.object(theirs).unwrap().counter(&wind()),
        1,
        "only during its controller's untap step"
    );
    let passed = act(&s, GameAction::PassPriority { player: P1 });
    let s = cast_at(&passed, "Test Untap", &[forest]);
    assert!(!tapped(&s, forest), "an effect untaps it");
    assert_eq!(s.object(forest).unwrap().counter(&wind()), 3);
}

/// Rule 502.3: a permanent that doesn't untap wouldn't untap, so nothing
/// replaces it.
#[test]
fn a_permanent_that_doesnt_untap_isnt_replaced() {
    let mut s = opponents_end_step()
        .permanent(P1, winds())
        .permanent(
            P1,
            artifact_with(
                "Weight",
                StaticAbility::Restriction {
                    filter: ObjectFilter::creature(),
                    restriction: Restriction::DoesntUntap,
                },
            ),
        )
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    put(&mut s, bear, wind(), 1);
    let s = next_upkeep(&s);
    assert!(tapped(&s, bear));
    assert_eq!(s.object(bear).unwrap().counter(&wind()), 1);
}

/// Rule 616.1: with a stun counter too (122.1d), one replacement applies and
/// the other has nothing left to replace; its controller may choose which.
#[test]
fn one_replacement_of_an_untapping_with_a_stun_counter_too() {
    let mut s = opponents_end_step()
        .permanent(P1, winds())
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stun = CounterKind::Named("stun".into());
    put(&mut s, bear, wind(), 2);
    put(&mut s, bear, stun.clone(), 2);
    let s = next_upkeep(&s);
    let bear = s.object(bear).unwrap();
    assert!(bear.tapped);
    let left = (bear.counter(&wind()), bear.counter(&stun));
    assert!(left == (0, 2) || left == (2, 1), "{left:?}");
}

/// Rules 502.3 / 611.2a: "doesn't untap during its controller's next two untap
/// steps": each affected object counts its own controller's, and untaps in
/// the third.
#[test]
fn not_untapping_during_the_next_two_untap_steps() {
    let hold = CardDefinition::instant(OracleId::new("test-hold"), "Test Hold", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::doesnt_untap_during_next_untap_steps(Objects::EachTarget, None, 2),
    );
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, hold)
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_at(&s, "Test Hold", &[mine, theirs]);
    let upkeep = |s: &GameState, turn: u32| {
        advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
    };
    // Turns 2, 4 and 6 are P1's; 3, 5 and 7 are P0's.
    let s = upkeep(&s, 4);
    assert!(tapped(&s, mine) && tapped(&s, theirs));
    let s = upkeep(&s, 5);
    assert!(tapped(&s, mine) && tapped(&s, theirs), "each its second");
    let s = upkeep(&s, 6);
    assert!(tapped(&s, mine) && !tapped(&s, theirs));
    let s = upkeep(&s, 7);
    assert!(!tapped(&s, mine));
    assert!(s.continuous_effects.is_empty());
}

/// Rule 502.3: "During your next untap step, as you untap your permanents,
/// return this land to its owner's hand": only that player's next untap
/// step, whether or not it's tapped or could untap, and only that once.
#[test]
fn rule_502_3_returned_as_you_untap_your_permanents() {
    let paradise = CardDefinition::land(OracleId::new("test-paradise"), "Paradise").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Green),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Controller)),
                    effect: Box::new(Effect::rule_about(Objects::This, |what| {
                        StaticAbility::ReturnsToHandAsYouUntap { what }
                    })),
                },
            ]),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, paradise.clone())
        .permanent(P0, paradise)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let land = s.find_on_battlefield_named(P0, "Paradise").unwrap();
    let s = activate(&s, P0, land, 0, vec![], Payment::default()).unwrap();
    let theirs = advance_until(&s, |s| s.turn.active_player == P1 && s.turn.step.is_main());
    assert!(theirs.object(land).unwrap().is_on_battlefield());
    let mine = advance_until(&theirs, |s| s.turn.active_player == P0);
    assert!(mine.object(land).is_none_or(|o| !o.is_on_battlefield()));
    let left = mine.find_on_battlefield_named(P0, "Paradise").unwrap();
    assert!(mine.find_in_hand_named(P0, "Paradise").is_some());
    assert_ne!(left, land, "the other one stays");
    let mine = advance_until(&mine, |s| s.turn.step.is_main());
    let back = play_land_named(&mine, "Paradise");
    let later = advance_until(&back, |s| s.turn.active_player == P1);
    let later = advance_until(&later, |s| s.turn.active_player == P0);
    assert_eq!(later.permanents_controlled_by(P0).len(), 2);
}

fn play_land_named(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    act(s, GameAction::play_land(P0, card).build())
}
