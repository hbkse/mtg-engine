//! Durations of continuous effects from resolving spells and abilities
//! (rule 611.2): "for as long as" (611.2b, including a duration that never
//! starts), "until the end of your next turn" (611.2a), and play
//! permissions lasting "for as long as you control [this]" or "until you
//! exile another card with [this]".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::DelayedAt;
use mtg_engine::*;

/// Rules 611.2a / 513.1: "until the next end step": an effect lasting past
/// the end of combat and the second main phase ends as the end step
/// begins, before "at the beginning of the next end step" triggers.
#[test]
fn an_effect_lasts_until_the_next_end_step() {
    let grow = CardDefinition::sorcery(OracleId::new("test-grow"), "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilTheNextEndStep,
                effect: Box::new(Effect::pump(0, 3, 3)),
            },
            Effect::delayed(
                mtg_engine::state::DelayedAt::NextEndStep,
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, grow)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Grow").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(5));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.power(bear), Some(5), "still in the second main phase");
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.power(bear), Some(2), "ended as the end step began");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "the trigger saw it as a 2/2");
}

fn flyer() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-flyer"), "Test Flyer", "{1}", &[], 1, 1)
        .with_keywords(&[Keyword::Flying])
}

/// "{0}[, extra costs]: target creature loses all abilities for as long as
/// [condition]."
fn warden(condition: ForAsLongAs, extra: Vec<Cost>) -> CardDefinition {
    let mut costs = vec![Cost::Mana(ManaCost::parse("{0}").unwrap())];
    costs.extend(extra);
    CardDefinition::creature(
        OracleId::new("test-warden"),
        "Test Warden",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        costs,
        vec![TargetSpec::creature()],
        Effect::ForAsLongAs {
            condition,
            effect: Box::new(Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
            )),
        },
    ))
}

fn has_flying(s: &GameState, id: ObjectId) -> bool {
    s.has_keyword(id, Keyword::Flying)
}

/// Rule 611.2b: "loses all abilities for as long as [this] remains on the
/// battlefield" outlasts the turn and ends as the source leaves.
#[test]
fn for_as_long_as_the_source_remains_on_the_battlefield() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, warden(ForAsLongAs::SourceRemainsOnBattlefield, vec![]))
        .permanent(P1, flyer())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let flyer = s.find_on_battlefield_named(P1, "Test Flyer").unwrap();
    let s = activate(
        &s,
        P0,
        warden,
        0,
        vec![Target::Object(flyer)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(!has_flying(&s, flyer));
    // Past the cleanup step: it doesn't end with the turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(!has_flying(&s, flyer));
    // The Warden is destroyed; the effect ends.
    let s = zones_destroy(&s, warden);
    assert!(has_flying(&s, flyer), "the effect ended with the Warden");
}

/// Destroys `id` with a test instant cast by its controller's opponent.
fn zones_destroy(s: &GameState, id: ObjectId) -> GameState {
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let caster = s.priority.unwrap();
    let s = Scenario::new().card_in_hand(caster, kill).add_to(s);
    let card = s.find_in_hand_named(caster, "Test Kill").unwrap();
    resolve_top(
        &cast_from(
            &s,
            caster,
            card,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Rule 611.2b: if the duration has ended before the effect would first
/// apply, it does nothing (it doesn't last forever).
#[test]
fn a_for_as_long_as_duration_that_never_starts_does_nothing() {
    let s = Scenario::new()
        .permanent(
            P0,
            warden(
                ForAsLongAs::SourceRemainsOnBattlefield,
                vec![Cost::SacrificeThis],
            ),
        )
        .permanent(P1, flyer())
        .build();
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let flyer = s.find_on_battlefield_named(P1, "Test Flyer").unwrap();
    let s = activate(
        &s,
        P0,
        warden,
        0,
        vec![Target::Object(flyer)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(has_flying(&s, flyer));
    assert!(s.continuous_effects.is_empty());
}

/// Rules 611.2b / 613.1b: "gain control of target creature for as long as
/// you control [this]": control reverts when the source leaves.
#[test]
fn control_for_as_long_as_you_control_the_source() {
    let thief =
        CardDefinition::creature(OracleId::new("test-thief"), "Test Thief", "{1}", &[], 1, 1)
            .with_ability(Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![TargetSpec::creature()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
            ));
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, thief)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let thief = s.find_on_battlefield_named(P0, "Test Thief").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            thief,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(
        s.object(bear).unwrap().controller,
        P0,
        "it outlasts the turn"
    );
    let s = zones_destroy(&s, thief);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// Rule 611.2a: "gain control of target creature until the end of your
/// next turn": it lasts through the opponent's turn and ends in the
/// cleanup step of the controller's next turn.
#[test]
fn control_until_the_end_of_your_next_turn() {
    let thrall = CardDefinition::sorcery(OracleId::new("test-thrall"), "Test Thrall", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::UntilEndOfYourNextTurn(Box::new(Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: true,
        })),
    );
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, thrall)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Thrall").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let s = advance_until(&s, |s| s.turn.number == 4);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// "Exile the top card of your library. You may play that card for as
/// long as you control this creature" (rule 611.2b) / "... until you exile
/// another card with this creature" (611.2a, 607.2a).
fn exiler(until: PlayUntil) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-exiler"),
        "Test Exiler",
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::seq(vec![
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    ))
}

#[test]
fn play_permission_for_as_long_as_you_control_the_source() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, exiler(PlayUntil::WhileYouControlSource))
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let exiler = s.find_on_battlefield_named(P0, "Test Exiler").unwrap();
    let s = resolve_top(&activate(&s, P0, exiler, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.play_permissions.len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.play_permissions.len(), 1, "it outlasts the turn");
    let s = zones_destroy(&s, exiler);
    assert!(s.play_permissions.is_empty());
}

/// Rule 611.2b: "you may play that card ... for as long as [this]
/// remains on the battlefield": it outlasts a change of control of the
/// source (unlike "for as long as you control"), and ends as it leaves.
#[test]
fn rule_611_2b_play_permission_while_the_source_remains_on_the_battlefield() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, exiler(PlayUntil::WhileSourceOnBattlefield))
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let exiler = s.find_on_battlefield_named(P0, "Test Exiler").unwrap();
    let s = resolve_top(&activate(&s, P0, exiler, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.play_permissions.len(), 1);
    let s = give_away(&s, P0, exiler);
    assert_eq!(s.play_permissions.len(), 1, "control changed, still there");
    let s = zones_destroy(&s, exiler);
    assert!(s.play_permissions.is_empty());
}

#[test]
fn play_permission_until_you_exile_another_card_with_the_source() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, exiler(PlayUntil::UntilSourceExilesAnother))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let exiler = s.find_on_battlefield_named(P0, "Test Exiler").unwrap();
    let s = resolve_top(&activate(&s, P0, exiler, 0, vec![], Payment::from_pool()).unwrap());
    let first = s.play_permissions[0].card;
    assert_eq!(s.object(first).unwrap().card.name, "Forest");
    let s = resolve_top(&activate(&s, P0, exiler, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.play_permissions.len(), 1);
    let second = s.play_permissions[0].card;
    assert_eq!(s.object(second).unwrap().card.name, "Island");
}

/// A sorcery: "Tap target creature. [then]".
fn tapper(then: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-tapper"), "Test Tapper", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::Tap(Objects::Target(0)), then]),
    )
}

fn cast_on(s: &GameState, caster: PlayerId, name: &str, target: ObjectId) -> GameState {
    let card = s.find_in_hand_named(caster, name).unwrap();
    resolve_top(
        &cast_from(
            s,
            caster,
            card,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn at(turn: u32, step: Step) -> impl Fn(&GameState) -> bool {
    move |s| s.turn.number == turn && s.turn.step == step
}

/// Rules 502.3 / 611.2a: "it doesn't untap during its controller's next
/// untap step": it stays tapped through that step (the caster's own untap
/// step doesn't count) and untaps in the one after.
#[test]
fn doesnt_untap_during_its_controllers_next_untap_step() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(
            P0,
            tapper(Effect::doesnt_untap_during_next_untap_step(
                Objects::Target(0),
                None,
            )),
        )
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_on(&s, P0, "Test Tapper", bear);
    assert!(tapped(&s, bear));
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert!(
        tapped(&s, bear),
        "it didn't untap in its controller's untap step"
    );
    assert!(
        s.continuous_effects.is_empty(),
        "the effect ended with that step"
    );
    let s = advance_until(&s, at(4, Step::Upkeep));
    assert!(!tapped(&s, bear), "it untaps in the next one");
}

/// Rule 611.2a: "doesn't untap during your next untap step" is the
/// controller's untap step.
#[test]
fn doesnt_untap_during_your_next_untap_step() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(
            P0,
            tapper(Effect::doesnt_untap_during_next_untap_step(
                Objects::Target(0),
                Some(PlayerRef::Controller),
            )),
        )
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_on(&s, P0, "Test Tapper", bear);
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert!(tapped(&s, bear));
    let s = advance_until(&s, at(5, Step::Upkeep));
    assert!(!tapped(&s, bear));
}

/// An artifact: "{0}, {T}: Target creature gets +1/+1 and doesn't untap
/// during its controller's untap step for as long as this artifact remains
/// tapped."
fn clamp() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-clamp"), "Test Clamp", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap()), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    }),
                },
                Effect::doesnt_untap_for_as_long_as(
                    Objects::Target(0),
                    Objects::This,
                    ObjectFilter::permanent().tapped(true),
                ),
            ]),
        ),
    )
}

/// Rule 611.2b: "for as long as this artifact remains tapped" lasts past
/// the turn and ends as it untaps.
#[test]
fn for_as_long_as_this_remains_tapped() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .permanent(P0, clamp())
        .battlefield_tapped(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let clamp = s.find_on_battlefield_named(P0, "Test Clamp").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            clamp,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(power + 1));
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert!(tapped(&s, bear), "the clamp is still tapped");
    assert_eq!(s.power(bear), Some(power + 1));
    // The clamp untaps in its controller's untap step: both effects end.
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert!(!tapped(&s, clamp));
    assert_eq!(s.power(bear), Some(power));
    let s = advance_until(&s, at(4, Step::Upkeep));
    assert!(!tapped(&s, bear));
}

/// Rule 611.2b: a "for as long as" duration that doesn't hold as the
/// ability resolves never starts.
#[test]
fn for_as_long_as_this_remains_tapped_never_starts_if_it_isnt() {
    let pumper = CardDefinition::artifact(OracleId::new("test-pumper"), "Test Pumper", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::creature()],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(true),
                },
                effect: Box::new(Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                }),
            },
        ));
    let s = Scenario::new()
        .permanent(P0, pumper)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let pumper = s.find_on_battlefield_named(P0, "Test Pumper").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pumper,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(power));
    assert!(s.continuous_effects.is_empty());
}

/// An artifact: "{T}: Gain control of target creature for as long as you
/// control this artifact and it remains tapped", "{0}: Untap this
/// artifact", "{0}: Tap this artifact".
fn singer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-singer"), "Test Singer", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().you_control().tapped(true),
                },
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::Untap(Objects::This),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::Tap(Objects::This),
        ))
}

/// Rule 611.2b: a "for as long as" duration of an ability begins as the
/// ability is put on the stack; once it ends before the ability resolves,
/// the effect does nothing, even if it holds again by then (Seasinger's
/// ruling: untapped and tapped again in response, it steals nothing).
#[test]
fn a_for_as_long_as_duration_that_ends_before_resolution_does_nothing() {
    let s = Scenario::new()
        .permanent(P0, singer())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let singer = s.find_on_battlefield_named(P0, "Test Singer").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        singer,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    // In response: untap it, then tap it again.
    let s = resolve_top(&activate(&s, P0, singer, 1, vec![], Payment::from_pool()).unwrap());
    assert!(!tapped(&s, singer));
    let s = resolve_top(&activate(&s, P0, singer, 2, vec![], Payment::from_pool()).unwrap());
    assert!(tapped(&s, singer));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// Rule 611.2b: left alone, the same ability steals the creature.
#[test]
fn a_for_as_long_as_duration_that_holds_until_resolution_applies() {
    let s = Scenario::new()
        .permanent(P0, singer())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let singer = s.find_on_battlefield_named(P0, "Test Singer").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            singer,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
}

/// Rule 611.2b: a "for as long as" duration that begins only as an earlier
/// instruction of the same ability resolves ("tap target creature; it gets
/// +3/+3 for as long as it remains tapped", like Eluge's and Braided Net's
/// counters) hasn't ended before the effect begins: its condition not
/// holding while the ability waits on the stack doesn't make it do nothing.
#[test]
fn a_for_as_long_as_duration_that_begins_during_resolution_applies() {
    let binder = CardDefinition::artifact(OracleId::new("test-binder"), "Test Binder", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(0, 3, 3)),
                },
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, binder)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let binder = s.find_on_battlefield_named(P0, "Test Binder").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        binder,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!tapped(&s, bear));
    let s = resolve_top(&s);
    assert!(tapped(&s, bear));
    assert_eq!(s.power(bear), Some(5));
}

fn pump_for(condition: ForAsLongAs) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-pump"), "Test Pump", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ForAsLongAs {
            condition,
            effect: Box::new(Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            }),
        },
    )
}

/// Rule 611.2a: "until your next upkeep" lasts through the other player's
/// turn and ends as the controller's upkeep begins.
#[test]
fn until_your_next_upkeep() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, pump_for(ForAsLongAs::UntilYourNextUpkeep))
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = cast_on(&s, P0, "Test Pump", bear);
    let s = advance_until(&s, at(2, Step::End));
    assert_eq!(
        s.power(bear),
        Some(power + 2),
        "through the opponent's turn"
    );
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert_eq!(s.power(bear), Some(power));
}

/// Rule 611.2a: "until the end of your next upkeep": created before an
/// upkeep it lasts through it; created during one, through the next one.
#[test]
fn until_the_end_of_your_next_upkeep() {
    let build = |turn_player: PlayerId, step: Step| {
        Scenario::new()
            .active_player(turn_player)
            .step(step)
            .card_in_hand(P0, pump_for(ForAsLongAs::UntilTheEndOfYourNextUpkeep))
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build(P0, Step::PrecombatMain);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = cast_on(&s, P0, "Test Pump", bear);
    let s = advance_until(&s, at(2, Step::Draw));
    assert_eq!(s.power(bear), Some(power + 2), "not the opponent's upkeep");
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert_eq!(s.power(bear), Some(power + 2));
    let s = advance_until(&s, at(3, Step::Draw));
    assert_eq!(s.power(bear), Some(power));

    // Created during your upkeep: that one doesn't count.
    let s = build(P0, Step::Upkeep);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_on(&s, P0, "Test Pump", bear);
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert_eq!(s.power(bear), Some(power + 2));
    let s = advance_until(&s, at(3, Step::Draw));
    assert_eq!(s.power(bear), Some(power));
    assert!(s.continuous_effects.is_empty());
}

/// Rule 611.2a: "this turn and next turn" ends in the cleanup step of the
/// next turn, whoever's it is.
#[test]
fn this_turn_and_next_turn() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, pump_for(ForAsLongAs::ThisTurnAndNextTurn))
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = cast_on(&s, P0, "Test Pump", bear);
    let s = advance_until(&s, at(2, Step::End));
    assert_eq!(s.power(bear), Some(power + 2));
    let s = advance_until(&s, at(3, Step::Upkeep));
    assert_eq!(s.power(bear), Some(power));
}

/// Rule 611.2a: "until a player casts a creature spell" ends as any player
/// casts one (601.2i), not with another spell.
#[test]
fn until_a_player_casts_a_creature_spell() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(
            P0,
            pump_for(ForAsLongAs::UntilAPlayerCasts(
                ObjectFilter::spell().with_type(CardType::Creature),
            )),
        )
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = cast_on(&s, P0, "Test Pump", bear);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let to = vec![Target::Player(P1)];
    let s = resolve_top(&cast_from(&s, P0, bolt, to, Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(power + 2), "not a creature spell");
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    assert_eq!(s.power(bear), Some(power + 2));
    let thopter = s.find_in_hand(P1, &ORNITHOPTER).unwrap();
    let s = cast_from(&s, P1, thopter, vec![], Payment::default()).unwrap();
    assert_eq!(s.power(bear), Some(power), "as the spell is cast");
}

/// Rule 611.2a: "until its controller's next untap step" ends as that
/// player's untap step begins, not with this turn.
#[test]
fn until_its_controllers_next_untap_step() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, pump_for(ForAsLongAs::UntilNextUntapStep(None)))
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = cast_on(&s, P0, "Test Pump", bear);
    let s = advance_until(&s, at(1, Step::End));
    assert_eq!(s.power(bear), Some(power + 2));
    let s = advance_until(&s, at(2, Step::Upkeep));
    assert_eq!(s.power(bear), Some(power));
    assert!(s.continuous_effects.is_empty());
}

/// Rule 611.2a: "can't attack during its controller's next turn" doesn't
/// apply during this turn, applies during that turn, and ends with it.
#[test]
fn cant_attack_during_its_controllers_next_turn() {
    let pin = CardDefinition::instant(OracleId::new("test-pin"), "Test Pin", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ForAsLongAs {
            condition: ForAsLongAs::DuringNextTurn(PlayerRef::ControllerOfTarget(0)),
            effect: Box::new(Effect::restrict(
                Objects::Target(0),
                Restriction::CantAttack,
            )),
        },
    );
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, pin)
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_on(&s, P0, "Test Pin", bear);
    assert!(!s.cant_attack(bear), "not during this turn");
    let s = advance_until(&s, at(2, Step::PrecombatMain));
    assert!(!s.cant_attack(bear));
    let s = advance_until(&s, at(3, Step::PrecombatMain));
    assert!(s.cant_attack(bear), "during its controller's next turn");
    let s = advance_until(&s, at(5, Step::PrecombatMain));
    assert!(!s.cant_attack(bear));
    assert!(s.continuous_effects.is_empty());
}

/// Rules 603.7b / 611.2a / 514.2: "until the end of your next turn,
/// whenever you cast a spell, you gain 1 life": it triggers each time
/// through the rest of this turn and all of your next turn, and ends in
/// that turn's cleanup step.
#[test]
fn a_delayed_whenever_until_the_end_of_your_next_turn() {
    let bold = CardDefinition::sorcery(OracleId::new("test-bold"), "Test Bold", "{0}").spell(
        vec![],
        Effect::delayed(
            DelayedAt::WheneverUntilEndOfYourNextTurn(Box::new(Trigger::you_cast(
                ObjectFilter::spell(),
            ))),
            Effect::gain_life(1),
        ),
    );
    let spark = |name: &str| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![], Effect::Sequence(vec![]))
    };
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .card_in_hand(P0, bold)
        .card_in_hand(P0, spark("Spark A"))
        .card_in_hand(P0, spark("Spark B"))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = cast_named(&s, "Test Bold");
    assert_eq!(s.player(P0).life, 20, "not for the spell that created it");
    let s = resolve_top(&cast_named(&s, "Spark A"));
    assert_eq!(s.player(P0).life, 21, "this turn");
    let s = advance_until(&s, at(3, Step::PrecombatMain));
    let s = resolve_top(&cast_named(&s, "Spark B"));
    assert_eq!(s.player(P0).life, 22, "your next turn");
    let s = advance_until(&s, at(3, Step::End));
    assert_eq!(s.delayed_triggers.len(), 1, "until that turn's cleanup");
    let s = advance_until(&s, |s| s.turn.number == 4);
    assert!(s.delayed_triggers.is_empty());
}

/// Rules 611.2a / 500.8 / 508.1d: "attacks during its controller's next
/// combat phase if able" (Sizzling Soloist's second resolution in a turn):
/// not during this turn's combat, only once that player's next combat phase
/// begins, and no longer once it has ended.
#[test]
fn a_requirement_lasts_through_that_players_next_combat_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[SIZZLING_SOLOIST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mut s = s;
    for _ in 0..2 {
        let thopter = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
        s = resolve_top(&cast_from(&s, P0, thopter, vec![], Payment::default()).unwrap());
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Object(bear)]);
        }
        s = resolve_top(&s);
    }
    assert!(!s.must_attack(bear), "not before its controller's combat");
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.must_attack(bear), "not before the combat phase begins");
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::BeginningOfCombat
    });
    assert!(s.must_attack(bear));
    // Declaring no attackers breaks the requirement (rule 508.1d).
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PostcombatMain
    });
    assert!(!s.must_attack(bear), "it ended with that combat phase");
    assert!(
        s.continuous_effects
            .iter()
            .all(|e| !e.affected.contains(&bear)
                || !matches!(
                    e.duration,
                    mtg_engine::state::Duration::ThroughNextCombatPhase { .. }
                ))
    );
}

/// Rules 608.2h / 611.2c / 201.4: "choose a nonland card name. Opponents
/// can't cast spells with the chosen name until your next turn": the name
/// is fixed as the effect begins, after the spell that chose it is gone.
#[test]
fn a_chosen_name_is_fixed_in_a_resolved_cant_cast_effect() {
    let probation =
        CardDefinition::sorcery(OracleId::new("test-probation"), "Test Probation", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell().chosen_name(),
                        casters: Who::You,
                    },
                ))),
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, probation)
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Probation").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = apply(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Lightning Bolt".into(),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.stack.is_empty());
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| e.duration == mtg_engine::state::Duration::UntilYourNextTurn(P0)),
        "until P0's next turn"
    );
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P1));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the chosen name can't be cast"
    );
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, shock)
                .targets(vec![Target::Player(P0)])
                .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// Rules 611.2a-b / 401.6: "until end of turn, for as long as that card
/// remains on top of your library, play with the top card of your library
/// revealed and you may play that card without paying its mana cost": it
/// ends with the turn, as the card leaves the top, and as the library is
/// shuffled.
#[test]
fn until_end_of_turn_for_as_long_as_a_card_stays_on_top() {
    let top = || ObjectFilter::card_in_library().top_of_library().you_own();
    let aperture = || {
        CardDefinition::sorcery(OracleId::new("test-aperture"), "Test Aperture", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(top())).named("revealed"),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::MatchesThisTurn {
                        what: Objects::named("revealed"),
                        filter: top(),
                    },
                    effect: Box::new(Effect::grant_player_abilities(vec![
                        Ability::Static(StaticAbility::PlayWithTopCardRevealed),
                        Ability::Static(StaticAbility::may_play_free(top())),
                    ])),
                },
            ]),
        )
    };
    let shuffle = CardDefinition::sorcery(OracleId::new("test-shuffle"), "Test Shuffle", "{0}")
        .spell(
            vec![],
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        );
    let s = Scenario::new()
        .turn(3)
        .library(P0, &[HILL_GIANT, HILL_GIANT, FOREST])
        .unknown_library(P1, 3)
        .card_in_hand(P0, aperture())
        .card_in_hand(P0, shuffle)
        .build();
    let open = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-aperture"),
        vec![],
        Payment::default(),
    ));
    assert!(open.top_card_revealed(P0));
    let giant = open.player(P0).library[0];
    let free = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Default::default()
    };
    // It's cast; the next card isn't revealed and can't be.
    let played = cast_from(&open, P0, giant, vec![], free.clone()).unwrap();
    assert!(!played.top_card_revealed(P0));
    let played = resolve_top(&played);
    let next = played.player(P0).library[0];
    assert!(cast_from(&played, P0, next, vec![], free.clone()).is_err());
    // A shuffle ends it, whatever is on top then.
    let shuffled = resolve_top(&cast(
        &open,
        P0,
        &OracleId::new("test-shuffle"),
        vec![],
        Payment::default(),
    ));
    assert!(!shuffled.top_card_revealed(P0));
    // So does the end of the turn.
    let later = advance_until(&open, |s| s.turn.active_player == P1);
    assert!(!later.top_card_revealed(P0));
    assert_eq!(later.player(P0).library[0], giant);
}
