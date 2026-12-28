//! Triggers that look back in time (rules 603.10c-e) and "do this only
//! once each turn" (603.2h).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Rules 608.2h / 113.7a: "whenever a creature you control dies, you gain
/// life equal to its power / toughness": the creature as it last existed
/// on the battlefield (a +1/+1 counter counts), not the card it became in
/// the graveyard.
#[test]
fn a_dies_trigger_reads_the_creatures_last_known_power() {
    for what in [Quantity::Power, Quantity::Toughness] {
        let mourner = CardDefinition::enchantment(OracleId::new("mourner"), "Mourner", "{0}")
            .with_ability(Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_control()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: what.clone(),
                    },
                },
            ));
        let s = Scenario::new()
            .permanent(P0, mourner)
            .battlefield(P0, &[BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, 23, "{what:?}: it was a 3/3");
    }
}

/// Rules 400.7 / 603.10a: "when this dies, ... the amount of damage dealt to
/// it this turn": the dying permanent, under the id it had on the
/// battlefield, is "this" for the trigger whose source is now its card in
/// the graveyard. Every damage event this turn counts; damage dealt to
/// another creature doesn't.
#[test]
fn a_dies_trigger_sees_the_damage_dealt_to_the_permanent_it_was() {
    let sponge = CardDefinition::creature(OracleId::new("sponge"), "Sponge", "{0}", &[], 1, 4)
        .with_ability(Ability::when_dies(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::SumEvents {
                event: EventFilter::new(EventKind::DamageDealt)
                    .object(ObjectFilter::attached_self()),
                window: Window::ThisTurn,
            },
        }));
    let s = Scenario::new()
        .permanent(P0, sponge)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let sponge = s.find_on_battlefield_named(P0, "Sponge").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(sponge)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sponge)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).life,
        25,
        "2 + 3 dealt to it; not the Shock to the bear"
    );
}

#[test]
fn captains_hook_destroys_the_creature_it_leaves() {
    // Rule 603.10c: moving the Hook to another creature destroys the first.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST, FOREST])
        .attached(P0, &CAPTAINS_HOOK, P0, &BEAR_CUB)
        .build();
    let hook = s.find_on_battlefield(P0, &CAPTAINS_HOOK).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(
        s.characteristics(bear)
            .unwrap()
            .subtypes
            .contains(&"Pirate".to_string())
    );
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hook,
            0,
            vec![Target::Object(lions)],
            Payment::tap(&forests[..1]),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1, "becomes unattached from the Bear Cub");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.power(lions), Some(4));
}

#[test]
fn captains_hook_leaving_the_battlefield_looks_back() {
    let s = Scenario::new()
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CAPTAINS_HOOK, P0, &BEAR_CUB)
        .battlefield(P1, &[CATHAR_COMMANDO])
        .build();
    // The Hook is destroyed: it becomes unattached as it leaves (603.10c).
    let hook = s.find_on_battlefield(P0, &CAPTAINS_HOOK).unwrap();
    let commando = s.find_on_battlefield(P1, &CATHAR_COMMANDO).unwrap();
    let s = GameState {
        priority: Some(P1),
        ..s
    };
    let s = activate(
        &s,
        P1,
        commando,
        1,
        vec![Target::Object(hook)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.find_on_battlefield(P0, &CAPTAINS_HOOK).is_none());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn ray_of_command_taps_the_creature_when_control_is_lost() {
    // Rule 603.10d: at cleanup control reverts; the delayed trigger taps it.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 4)
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[RAY_OF_COMMAND])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAY_OF_COMMAND,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup && s.priority.is_some());
    assert_eq!(s.object(bear).unwrap().controller, P1);
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn lullmage_mentor_triggers_when_you_counter_a_spell() {
    // Rule 603.10e.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[LULLMAGE_MENTOR])
        .hand(P0, &[CANCEL])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let bolt = match s.stack[0].source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => unreachable!(),
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &CANCEL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.stack.len(), 1, "the Mentor's trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield_named(P0, "Merfolk Token").is_some());
}

#[test]
fn ondu_spiritdancer_copies_only_once_each_turn() {
    // Rule 603.2h: once a copy was made this turn, it no longer triggers
    // (the copy itself entering doesn't make another).
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[ONDU_SPIRITDANCER])
        .hand(P0, &[AUTHORITY_OF_THE_CONSULS, AUTHORITY_OF_THE_CONSULS])
        .build();
    let cards = s.player(P0).hand.clone();
    let s = resolve_top(&cast_from(&s, P0, cards[0], vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(
        s.find_all_on_battlefield(P0, &AUTHORITY_OF_THE_CONSULS)
            .len(),
        2
    );
    assert!(
        s.stack.is_empty(),
        "the token entering doesn't trigger it again"
    );
    let s = resolve_top(&cast_from(&s, P0, cards[1], vec![], Payment::from_pool()).unwrap());
    assert!(s.stack.is_empty(), "done this turn");
}

/// Rules 113.6k / 603.10a: "Whenever a creature you control dies while
/// this card is in your graveyard" works only from the graveyard, and a
/// dies trigger looks back in time: when the card itself dies, alone or
/// with other creatures, it wasn't in the graveyard just before, so
/// nothing triggers (Furious Forebear).
#[test]
fn a_graveyard_dies_trigger_doesnt_see_its_own_card_die() {
    let s = Scenario::new()
        .battlefield(P0, &[FURIOUS_FOREBEAR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let forebear = s.find_on_battlefield(P0, &FURIOUS_FOREBEAR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(forebear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &FURIOUS_FOREBEAR).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none(), "alone");

    let s = Scenario::new()
        .battlefield(P0, &[FURIOUS_FOREBEAR, BEAR_CUB])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &FURIOUS_FOREBEAR).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "dying together with another creature"
    );
}

/// Rule 113.6k: the graveyard ability doesn't work on the battlefield.
#[test]
fn a_graveyard_dies_trigger_doesnt_work_from_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[FURIOUS_FOREBEAR, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Rule 101.4: "each player sacrifices two creatures": each player chooses
/// in APNAP order, then they're all sacrificed at once, so a "whenever
/// another creature dies" permanent sacrificed with them sees the other
/// player's creatures die too (603.10a), and the deaths are one event.
#[test]
fn each_player_sacrifices_at_the_same_time() {
    let s = Scenario::new()
        .battlefield(P0, &[POISON_TIP_ARCHER, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[ABYSSAL_GORESTALKER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let archer = s.find_on_battlefield(P0, &POISON_TIP_ARCHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ABYSSAL_GORESTALKER,
        vec![],
        Payment::from_pool(),
    )));
    let mut s = choose(&s, P0, vec![archer, bears]);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    // The Bears, the Cub and the Giant.
    assert_eq!(s.player(P1).life, 17);
}

/// A creature with "whenever [who] gains control of a permanent [from
/// you], you gain 1 life".
fn control_watcher(trigger: EventFilter) -> CardDefinition {
    CardDefinition::creature(OracleId::new("watcher"), "Watcher", "{0}", &["Rogue"], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::On(trigger),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ))
}

/// A sorcery giving the opponent control of `what`.
fn hand_over(what: Objects) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("hand over"), "hand over", "{0}").spell(
        vec![],
        Effect::GainControl {
            what,
            player: PlayerRef::EachOpponent,
            until_end_of_turn: false,
        },
    )
}

fn cast_hand_over(s: &GameState) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &OracleId::new("hand over"),
        vec![],
        Payment::from_pool(),
    ))
}

/// Rules 603.10d / 603.3a: "whenever an opponent gains control of a
/// permanent from you" looks back in time: an opponent gaining control of
/// the watcher itself triggers it, controlled by the player who controlled
/// it then; handed over together with another permanent, it triggers for
/// each (Zidane, Tantalus Thief's ruling).
#[test]
fn an_opponent_gaining_control_from_you_looks_back_in_time() {
    let watcher = || control_watcher(EventFilter::gains_control(Who::Opponent, Who::You));
    let s = Scenario::new()
        .permanent(P0, watcher())
        .card_in_hand(
            P0,
            hand_over(Objects::Matching(ObjectFilter::creature().named("Watcher"))),
        )
        .build();
    let s = cast_hand_over(&s);
    let w = s
        .find_on_battlefield_named(P1, "Watcher")
        .expect("handed over");
    assert_eq!(s.object(w).unwrap().controller, P1);
    assert_eq!(s.stack.len(), 1, "it saw itself handed over");
    assert_eq!(s.stack[0].controller, P0, "603.3a: its controller then");
    assert_eq!(resolve_top(&s).player(P0).life, 21);

    let s = Scenario::new()
        .permanent(P0, watcher())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            hand_over(Objects::Matching(ObjectFilter::creature().you_control())),
        )
        .build();
    let s = cast_hand_over(&s);
    assert_eq!(s.stack.len(), 2, "one trigger for each permanent");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 603.10d looks back only for losing control: "whenever you gain
/// control of a permanent" on a permanent handed to an opponent triggers
/// for its new controller, who gained control of it.
#[test]
fn gaining_control_of_a_watcher_triggers_for_its_new_controller() {
    for gained in [
        EventFilter::new(EventKind::ControlChanged).by(Who::You),
        // "... from another player" is no more about losing it.
        EventFilter::gains_control(Who::You, Who::Opponent),
    ] {
        let s = Scenario::new()
            .permanent(P0, control_watcher(gained))
            .card_in_hand(
                P0,
                hand_over(Objects::Matching(ObjectFilter::creature().named("Watcher"))),
            )
            .build();
        let s = cast_hand_over(&s);
        assert_eq!(s.stack.len(), 1);
        assert_eq!(s.stack[0].controller, P1);
        assert_eq!(resolve_top(&s).player(P1).life, 21);
    }
}

/// Rules 603.10d / 701.12b: exchanging control happens all at once, so each
/// permanent is judged by who controlled it before either changed, whichever
/// of the two is older.
#[test]
fn an_exchange_triggers_only_for_the_one_who_lost_the_watcher() {
    let swap = || {
        CardDefinition::sorcery(OracleId::new("swap"), "swap", "{0}").spell(
            vec![],
            Effect::ExchangeControl {
                a: Objects::Matching(ObjectFilter::creature().you_control()),
                b: Objects::Matching(ObjectFilter::creature().opponent_controls()),
            },
        )
    };
    let watcher = || control_watcher(EventFilter::gains_control(Who::Opponent, Who::You));
    let after = |s: Scenario| {
        resolve_top(&cast(
            &s.card_in_hand(P0, swap()).build(),
            P0,
            &OracleId::new("swap"),
            vec![],
            Payment::from_pool(),
        ))
    };
    for watcher_first in [true, false] {
        let s = Scenario::new();
        let s = after(match watcher_first {
            true => s.permanent(P0, watcher()).battlefield(P1, &[GRIZZLY_BEARS]),
            false => s.battlefield(P1, &[GRIZZLY_BEARS]).permanent(P0, watcher()),
        });
        assert_eq!(s.stack.len(), 1, "watcher first: {watcher_first}");
        assert_eq!(s.stack[0].controller, P0);
    }
    // A watcher on each side: each sees itself lost, not the other.
    let s = after(
        Scenario::new()
            .permanent(P0, watcher())
            .permanent(P1, watcher()),
    );
    let mut controllers: Vec<_> = s.stack.iter().map(|e| e.controller).collect();
    controllers.sort();
    assert_eq!(controllers, [P0, P1]);
}

/// An artifact: "whenever one or more artifacts you control leave the
/// battlefield [during your turn], you gain 1 life [only once each turn]",
/// and "{T}, Sacrifice an artifact: you gain 2 life".
fn artifact_leave_watcher(during_your_turn: bool, once_each_turn: bool) -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    let trigger = Trigger::OneOrMore(EventFilter::leaves_battlefield(artifact().you_control()));
    let effect = Effect::gain_life(1);
    let mut watch = if during_your_turn {
        Ability::triggered_if(trigger, Condition::YourTurn, vec![], effect)
    } else {
        Ability::triggered(trigger, vec![], effect)
    };
    if once_each_turn {
        watch = watch.triggers_only_once_each_turn();
    }
    CardDefinition::artifact(OracleId::new("artifact watcher"), "Artifact Watcher", "{0}")
        .with_ability(watch.with_text("You gain 1 life."))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeMatching(artifact())],
                vec![],
                Effect::gain_life(2),
            )
            .with_text("You gain 2 life."),
        )
}

/// Rule 603.10a: "whenever one or more artifacts you control leave the
/// battlefield" is a leaves-the-battlefield ability, so it looks back in
/// time: the artifact with it sacrificed to its own ability (Oni-Cult
/// Anvil) triggers it, also when it triggers only during your turn and
/// only once each turn.
#[test]
fn a_one_or_more_leave_trigger_sees_its_own_artifact_sacrificed() {
    for (during_your_turn, once_each_turn) in [(false, false), (true, false), (true, true)] {
        let s = Scenario::new()
            .permanent(P0, artifact_leave_watcher(during_your_turn, once_each_turn))
            .build();
        let watcher = s.find_on_battlefield_named(P0, "Artifact Watcher").unwrap();
        let s = activate(
            &s,
            P0,
            watcher,
            1,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(watcher)],
                ..Payment::default()
            },
        )
        .unwrap();
        assert_eq!(
            s.stack.len(),
            2,
            "the ability and the leaves trigger ({during_your_turn}, {once_each_turn})"
        );
        let s = resolve_top(&resolve_top(&s));
        assert_eq!(s.player(P0).life, 23);
    }
}

/// Rules 603.10a / 603.2c: destroyed together with another artifact, the
/// watcher sees both leave and triggers once.
#[test]
fn a_one_or_more_leave_trigger_leaving_with_others_triggers_once() {
    let s = Scenario::new()
        .permanent(P0, artifact_leave_watcher(true, false))
        .battlefield(P0, &[SOL_RING])
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("artifact wrath"), "artifact wrath", "{0}")
                .spell(
                    vec![],
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )),
                ),
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("artifact wrath"),
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "one trigger for the group");
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 400.7 / 603.10a: in a dies trigger, "it" is the permanent that was
/// on the battlefield: the damage dealt to it this turn, and the creatures
/// it was blocking.
#[test]
fn a_dies_trigger_finds_what_happened_to_the_permanent_it_was() {
    let martyr = CardDefinition::creature(OracleId::new("test-martyr"), "Martyr", "{1}", &[], 0, 1)
        .with_ability(Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().in_combat_with_source(),
                )),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .object(ObjectFilter::in_zone(FilterZone::Any).among(Objects::This)),
                        window: Window::ThisTurn,
                    },
                },
            ]),
        ));
    let wall = CardDefinition::creature(OracleId::new("test-hulk"), "Hulk", "{1}", &[], 4, 9);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, wall)
        .permanent(P1, martyr)
        .build();
    let hulk = s.find_on_battlefield_named(P0, "Hulk").unwrap();
    let martyr = s.find_on_battlefield_named(P1, "Martyr").unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[hulk], P1));
    let s = advance_until(&block(&s, P1, martyr, hulk), |s| !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.object(hulk).is_none());
    assert_eq!(s.player(P1).life, 24);
}

/// Rules 701.21a / 603.2: "is put into a graveyard, if it wasn't
/// sacrificed" doesn't trigger for a sacrifice.
#[test]
fn a_dies_trigger_can_leave_out_sacrifices() {
    let mourner = CardDefinition::artifact(OracleId::new("test-mourner"), "Mourner", "{1}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::dies(ObjectFilter::creature()).without(EventPredicate::BySacrifice),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let ends = |effect| {
        let end = CardDefinition::sorcery(OracleId::new("test-end"), "End", "{0}")
            .spell(vec![TargetSpec::creature()], effect);
        let s = Scenario::new()
            .permanent(P0, mourner.clone())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, end)
            .build();
        let bears = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
        let end = OracleId::new("test-end");
        let s = resolve_stack(&cast(&s, P0, &end, vec![bears], Payment::default()));
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        s.player(P0).life
    };
    assert_eq!(ends(Effect::Destroy(Objects::Target(0))), 21);
    assert_eq!(ends(Effect::sacrifice(Objects::Target(0))), 20);
}

/// "Simultaneously sacrifices [a permanent] and returns [a card] to the
/// battlefield".
fn swap() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::sorcery(OracleId::new("test-swap"), "Test Swap", "{0}").spell(
        vec![
            TargetSpec::object(artifact()),
            TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact)),
        ],
        Effect::AsOthersEnter {
            enter: Box::new(Effect::put_onto_battlefield(Objects::Target(1))),
            with: Box::new(Effect::sacrifice(Objects::Target(0))),
        },
    )
}

/// Rules 603.6a / 603.10a: the permanent leaving doesn't see the other
/// enter, nor does the one entering see it leave; one that was there and
/// stays sees both.
#[test]
fn one_enters_as_another_leaves() {
    let watcher = |name: &str, enters: i32, leaves: i32| {
        let gain = Effect::gain_life;
        CardDefinition::artifact(OracleId::new(name), name, "{0}")
            .with_ability(Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .other(),
                ),
                vec![],
                gain(enters),
            ))
            .with_ability(Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    FilterZone::Battlefield,
                ),
                vec![],
                gain(leaves),
            ))
    };
    let s = Scenario::new()
        .permanent(P0, watcher("leaving", 1, 10))
        .permanent(P0, watcher("staying", 100, 1_000))
        .card_in_graveyard(P0, watcher("entering", 10_000, 100_000))
        .card_in_hand(P0, swap())
        .build();
    let leaving = s
        .find_on_battlefield(P0, &OracleId::new("leaving"))
        .unwrap();
    let entering = s.find_in_graveyard(P0, &OracleId::new("entering")).unwrap();
    let mut s = cast(
        &s,
        P0,
        &OracleId::new("test-swap"),
        vec![Target::Object(leaving), Target::Object(entering)],
        Payment::default(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P0, &OracleId::new("leaving")).is_some());
    assert!(
        s.find_on_battlefield(P0, &OracleId::new("entering"))
            .is_some()
    );
    // The one leaving saw itself leave; the one staying saw both.
    assert_eq!(s.player(P0).life, 20 + 10 + 100 + 1_000);
}

/// Rule 614.12: what it chooses as it enters is chosen with the other still
/// on the battlefield: it may enter as a copy of it.
#[test]
fn one_entering_as_another_leaves_may_copy_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE])
        .card_in_graveyard(
            P0,
            CardDefinition::artifact(OracleId::new("test-mimic"), "Test Mimic", "{0}")
                .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
                    of: ObjectFilter::permanent().with_type(CardType::Artifact),
                    except: CopyExceptions::default(),
                    then: None,
                })),
        )
        .card_in_hand(P0, swap())
        .build();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let mimic = s
        .find_in_graveyard(P0, &OracleId::new("test-mimic"))
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-swap"),
        vec![Target::Object(stone), Target::Object(mimic)],
        Payment::default(),
    ));
    let s = choose(&s, P0, vec![stone]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &MIND_STONE).is_some());
    let [copy] = s.battlefield[..] else {
        panic!("one permanent is left: {:?}", s.battlefield)
    };
    assert_eq!(s.characteristics(copy).unwrap().name, "Mind Stone");
}

/// Rule 603.10a: "whenever a creature dealt damage by this creature this
/// turn dies" also triggers when the two die at the same time (Rot Wolf's
/// ruling): the damage was dealt by the permanent this was.
#[test]
fn a_creature_dies_with_the_one_that_dealt_it_damage() {
    let wolf = |toughness| {
        CardDefinition::creature(OracleId::new("test-wolf"), "Wolf", "{0}", &[], 2, toughness)
            .with_ability(Ability::triggered(
                Trigger::dies(ObjectFilter::creature().damaged_by_source()),
                vec![],
                Effect::gain_life(3),
            ))
    };
    let fight = |toughness| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, wolf(toughness))
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let wolf = s.find_on_battlefield_named(P0, "Wolf").unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[wolf], P1));
        let s = block(&s, P1, bears, wolf);
        let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
        (
            s.find_on_battlefield_named(P0, "Wolf").is_some(),
            resolve_stack(&s).player(P0).life,
        )
    };
    assert_eq!(fight(2), (false, 23), "both die");
    assert_eq!(fight(3), (true, 23), "it survives");
}

/// Rules 506.5 / 603.10a: "if it was attacking or blocking alone" of a
/// creature that died is judged as it was just before: two attackers dying
/// at the same time weren't alone, a lone attacker and its lone blocker
/// each were, two blockers weren't.
#[test]
fn a_dead_creature_was_attacking_or_blocking_alone() {
    let witness = || {
        CardDefinition::enchantment(OracleId::new("test-witness"), "Witness", "{0}").with_ability(
            Ability::triggered_if(
                Trigger::dies(ObjectFilter::creature()),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).attacking_alone(),
                        ObjectFilter::in_zone(FilterZone::Any).blocking_alone(),
                    ]),
                },
                vec![],
                Effect::gain_life(1),
            ),
        )
    };
    let fight = |attackers: usize, blocks: &[(usize, usize)]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, witness())
            .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .build();
        let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
        let theirs = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &mine[..attackers], P1));
        let pairs: Vec<_> = blocks.iter().map(|(b, a)| (theirs[*b], mine[*a])).collect();
        let alone = ObjectFilter::creature().blocking_alone();
        let s = try_declare_blocks(&s, P1, &pairs).unwrap();
        let blocking_alone = s.objects_matching(&alone, P1, None);
        if let [(b, _)] = blocks {
            assert_eq!(blocking_alone, vec![theirs[*b]]);
        } else {
            assert!(blocking_alone.is_empty());
        }
        let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
        s.stack.len()
    };
    assert_eq!(fight(1, &[(0, 0)]), 2, "each was alone");
    assert_eq!(fight(2, &[(0, 0), (1, 1)]), 0, "none of the four was");
    assert_eq!(fight(2, &[(0, 0)]), 1, "only the blocker");
}

/// Rules 603.6c / 603.10: "is put into a graveyard from anywhere" doesn't
/// look back, even for a permanent: what the card is in the graveyard
/// counts, not what it was on the battlefield. "Dies" does look back.
#[test]
fn rule_603_6c_from_anywhere_judges_the_card_where_it_went() {
    let to_graveyard = EventFilter::new(EventKind::ZoneChange).to(FilterZone::Graveyard);
    let watch = |name: &str, on: EventFilter| {
        CardDefinition::enchantment(OracleId::new(name), name, "{0}").with_ability(
            Ability::triggered(
                Trigger::On(on),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("You gain 1 life."),
        )
    };
    let land = || ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land);
    // "Creatures are lands" (and nothing else).
    let terraform = CardDefinition::enchantment(OracleId::new("terraform"), "Terraform", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                set_types: Some(vec![CardType::Land]),
                ..Default::default()
            },
        }));
    let bury = CardDefinition::sorcery(OracleId::new("bury"), "Bury", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let triggers = |on: EventFilter| {
        let s = Scenario::new()
            .permanent(P0, watch("Watch", on))
            .permanent(P0, terraform.clone())
            .battlefield(P0, &[BEAR_CUB])
            .card_in_hand(P0, bury.clone())
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(P0, "Bury").unwrap();
        let cast = cast_from(&s, P0, card, vec![Target::Object(bear)], Payment::default());
        resolve_top(&cast.unwrap()).stack.len()
    };
    assert_eq!(triggers(to_graveyard.clone().object(land())), 0);
    let creature = ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature);
    assert_eq!(triggers(to_graveyard.clone().object(creature.clone())), 1);
    let from_battlefield = to_graveyard.from(FilterZone::Battlefield);
    assert_eq!(triggers(from_battlefield.clone().object(land())), 1);
    assert_eq!(triggers(from_battlefield.object(creature)), 0);
}

/// Rule 603.10a: an ability that triggers when an object all players can
/// see is put into a hand or library looks back in time: "whenever one or
/// more cards are put into a library from anywhere" sees its own permanent
/// go, and the others that go with it; about a graveyard, it doesn't.
#[test]
fn put_into_a_library_or_hand_from_anywhere_looks_back() {
    let watcher = |to| {
        CardDefinition::creature(OracleId::new("watcher"), "Watcher", "{0}", &[], 1, 1)
            .with_ability(Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .with(EventPredicate::To(to))
                        .object(ObjectFilter::in_zone(FilterZone::Any)),
                ),
                vec![],
                Effect::gain_life(1),
            ))
    };
    let creatures = || Objects::Matching(ObjectFilter::creature());
    for (to, sweep, triggers) in [
        (
            FilterZone::Library,
            Effect::PutIntoLibrary {
                what: creatures(),
                position: LibraryPosition::Shuffled,
            },
            2,
        ),
        (FilterZone::Hand, Effect::ReturnToHand(creatures()), 2),
        (
            FilterZone::Graveyard,
            Effect::PutIntoGraveyard(creatures()),
            0,
        ),
    ] {
        let sweep =
            CardDefinition::sorcery(OracleId::new("sweep"), "Sweep", "{0}").spell(vec![], sweep);
        let s = Scenario::new()
            .permanent(P0, watcher(to))
            .battlefield(P0, &[BEAR_CUB])
            .card_in_hand(P0, sweep)
            .build();
        let sweep = s.find_in_hand_named(P0, "Sweep").unwrap();
        let s = resolve_top(&cast_from(&s, P0, sweep, vec![], Payment::default()).unwrap());
        assert!(s.find_on_battlefield_named(P0, "Watcher").is_none());
        assert_eq!(s.stack.len(), triggers, "{to:?}");
    }
}

/// Rules 603.10a / 607.2d: "whenever a creature of the chosen type dies" sees
/// its own source die, when that's of the type chosen for it.
#[test]
fn a_dying_creature_of_its_own_chosen_type_triggers_itself() {
    for (named, life) in [("Bear", 21), ("Goblin", 20)] {
        let elder = CardDefinition::creature(
            OracleId::new("test-elder"),
            "Test Elder",
            "{0}",
            &["Bear"],
            2,
            2,
        )
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::triggered(
            Trigger::dies(ObjectFilter::creature().chosen_type()),
            vec![],
            Effect::gain_life(1),
        ));
        let s = Scenario::new()
            .card_in_hand(P0, elder)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = OracleId::new("test-elder");
        let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::default()));
        let s = name(&s, P0, named);
        let elder = s.find_on_battlefield(P0, &id).unwrap();
        let mut s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(elder)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(s.player(P0).life, life, "{named}");
    }
}
