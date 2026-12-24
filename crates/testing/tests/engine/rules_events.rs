//! Events and the game's record of them (rule 700.1): texts about what
//! happened this turn or last turn are queries over the turn's events
//! (`Condition::Happened`, `Amount::CountEvents`, `Amount::SumEvents`,
//! looking back per rule 603.10), and a trigger event is a pattern over
//! events (`Trigger::On`, rule 603.2). The cards here are ad hoc
//! compositions, to show that such texts need no engine support of their
//! own.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

fn sorcery(id: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(vec![], effect)
}

fn gain(amount: Amount) -> Effect {
    Effect::GainLife {
        player: PlayerRef::Controller,
        amount,
    }
}

fn gain_if(condition: Condition, n: i32) -> Effect {
    Effect::If {
        condition,
        then: Box::new(gain(Amount::Fixed(n))),
        otherwise: None,
    }
}

fn cast_and_resolve(s: &GameState, player: PlayerId, card: &str) -> GameState {
    let card = s.find_in_hand(player, &OracleId::new(card)).unwrap();
    resolve_top(&cast_from(s, player, card, vec![], Payment::from_pool()).unwrap())
}

/// Rules 603.10 / 601.2a: looking back at a spell cast this turn, the zone
/// it was cast from is known: "if you cast a spell from anywhere other than
/// your hand this turn" doesn't count one cast from the hand, "from your
/// hand" does.
#[test]
fn a_spell_cast_this_turn_is_judged_by_the_zone_it_was_cast_from() {
    let cast = |spells: ObjectFilter| Condition::Happened {
        event: EventFilter::new(EventKind::SpellCast)
            .by(Who::You)
            .object(spells),
        window: Window::ThisTurn,
    };
    let check = sorcery(
        "Check",
        Effect::Sequence(vec![
            gain_if(cast(ObjectFilter::spell().not_cast_from_hand()), 1),
            gain_if(cast(ObjectFilter::spell().cast_from(FilterZone::Hand)), 10),
        ]),
    );
    let s = Scenario::new().card_in_hand(P0, check).build();
    let s = cast_and_resolve(&s, P0, "Check");
    assert_eq!(s.player(P0).life, 30);
}

/// Rule 603.10 (looking back): "if a Frog entered the battlefield under
/// your control this turn" is about the Frog as it entered, whatever
/// happened to it since: still true after it changed control (Lilypad
/// Village's ruling).
#[test]
fn a_permanent_that_entered_this_turn_is_judged_as_it_entered() {
    let frog = CardDefinition::creature(OracleId::new("Frog"), "Frog", "{0}", &["Frog"], 1, 1);
    let check = sorcery(
        "Check",
        gain_if(
            Condition::Happened {
                event: EventFilter::new(EventKind::Entered)
                    .object(ObjectFilter::creature().you_control().subtype("Frog")),
                window: Window::ThisTurn,
            },
            1,
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, frog)
        .card_in_hand(P0, check)
        .hand(P0, &[SWITCHEROO])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_and_resolve(&s, P0, "Frog");
    let frog = s.find_on_battlefield_named(P0, "Frog").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWITCHEROO,
        vec![Target::Object(frog), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(frog).unwrap().controller, P1);
    let s = cast_and_resolve(&s, P0, "Check");
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 508.1 / 603.10: "if you attacked with a Rogue this turn" is about
/// each attacker as it was declared: still true after the Rogue changed
/// control (Robber of the Rich's ruling: "you attacked with a Rogue that
/// turn").
#[test]
fn an_attacker_is_judged_as_it_was_declared() {
    let rogue = CardDefinition::creature(OracleId::new("Rogue"), "Rogue", "{0}", &["Rogue"], 1, 1);
    let check = sorcery(
        "Check",
        gain_if(
            Condition::Happened {
                event: EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().you_control().subtype("Rogue")),
                window: Window::ThisTurn,
            },
            1,
        ),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, rogue)
        .card_in_hand(P0, check)
        .hand(P0, &[SWITCHEROO])
        .battlefield(P1, &[BEAR_CUB])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let rogue = s.find_on_battlefield_named(P0, "Rogue").unwrap();
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[rogue], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWITCHEROO,
        vec![Target::Object(rogue), Target::Object(bear)],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(rogue).unwrap().controller, P1);
    let s = cast_and_resolve(&s, P0, "Check");
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn last_turn_is_the_turn_before_this_one() {
    // "If you were dealt noncombat damage last turn": true the turn after
    // the damage, and not about this turn.
    let ping = sorcery(
        "Ping Each Opponent",
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: Amount::Fixed(1),
        },
    );
    let dealt = |window| Condition::Happened {
        event: EventFilter::player_dealt_damage(Who::You, Some(false)),
        window,
    };
    let recall = sorcery(
        "Recall the Sting",
        Effect::Sequence(vec![
            gain_if(dealt(Window::LastTurn), 5),
            gain_if(dealt(Window::ThisTurn), 100),
        ]),
    );
    let s = Scenario::new()
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .card_in_hand(P0, ping)
        .card_in_hand(P1, recall)
        .build();
    let s = cast_and_resolve(&s, P0, "Ping Each Opponent");
    assert_eq!(s.player(P1).life, 19);

    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    let s = cast_and_resolve(&s, P1, "Recall the Sting");

    assert_eq!(s.player(P1).life, 24, "only last turn's damage counts");
}

/// Rule 110.2: "a creature entered the battlefield under your control this
/// turn" is about the controller it entered under, recorded with the
/// event: one that entered under yours and was given away still counts.
#[test]
fn entered_under_your_control_is_the_controller_it_entered_under() {
    let count = || {
        sorcery(
            "Census",
            gain(Amount::CountEvents {
                event: EventFilter::enters(ObjectFilter::creature()).by(Who::You),
                window: Window::ThisTurn,
            }),
        )
    };
    let give = CardDefinition::sorcery(OracleId::new("give"), "give", "{0}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::EachOpponent,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .card_in_hand(P0, give)
        .card_in_hand(P0, count())
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("give"),
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(cub).unwrap().controller, P1);
    let s = cast_and_resolve(&s, P0, "Census");
    assert_eq!(s.player(P0).life, 21, "it entered under P0's control");
}

#[test]
fn counts_and_sums_look_back_at_the_turn() {
    // "Gain 1 life for each creature that attacked this turn, then life
    // equal to the combat damage dealt to your opponents this turn."
    let tally = sorcery(
        "Tally the Raid",
        Effect::Sequence(vec![
            gain(Amount::CountEvents {
                event: EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().you_control()),
                window: Window::ThisTurn,
            }),
            gain(Amount::SumEvents {
                event: EventFilter::player_dealt_damage(Who::Opponent, Some(true)),
                window: Window::ThisTurn,
            }),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .card_in_hand(P0, tally)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear, lions], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    assert_eq!(s.player(P1).life, 16);

    let s = cast_and_resolve(&s, P0, "Tally the Raid");

    assert_eq!(s.player(P0).life, 20 + 2 + 4);
}

/// Rules 205.2a / 601.2i / 400.7: "for each card type among spells you've
/// cast this turn" reads each spell as it was cast, even once it has
/// resolved into a permanent (a new object): a creature spell and an
/// instant spell are two types, and a second creature spell adds none.
#[test]
fn card_types_among_spells_cast_this_turn() {
    let tally = sorcery(
        "Tally the Types",
        gain(Amount::CardTypesAmongEvents {
            event: EventFilter::cast(Who::You, ObjectFilter::spell()),
            window: Window::ThisTurn,
        }),
    );
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS, LIGHTNING_BOLT])
        .card_in_hand(P0, tally)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap());
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, lions, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let life = s.player(P0).life;
    let s = cast_and_resolve(&s, P0, "Tally the Types");
    // Creature, instant and the sorcery itself (cast this turn too).
    assert_eq!(s.player(P0).life, life + 3);
}

#[test]
fn a_trigger_event_is_any_event_pattern() {
    // "Whenever you play a land, you gain 1 life."
    let totem = CardDefinition::enchantment(OracleId::new("Land Totem"), "Land Totem", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                vec![],
                gain(Amount::Fixed(1)),
            )
            .with_text("Whenever you play a land, you gain 1 life."),
        );
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .card_in_hand(P0, totem)
        .build();
    let s = cast_and_resolve(&s, P0, "Land Totem");

    let s = play_land(&s, P0, &FOREST);

    assert_eq!(s.stack.len(), 1, "playing the land triggered");
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// "Whenever an opponent gains control of a permanent from you, you gain 1
/// life."
fn control_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Control Watch"), "Control Watch", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::gains_control(Who::Opponent, Who::You)),
            vec![],
            gain(Amount::Fixed(1)),
        ))
}

/// "Whenever this deals combat damage to a player, if that player attacked
/// you during their last turn, you gain 5 life": the event's "you" is the
/// ability's controller, the turn the other player's
/// (`Window::ThatPlayersLastTurn`, rule 500.1), and only their most recent
/// one.
#[test]
fn an_event_of_that_players_last_turn() {
    let avenger = || {
        CardDefinition::creature(OracleId::new("test-avenger"), "Avenger", "{1}", &[], 1, 1)
            .with_ability(Ability::triggered_if(
                Trigger::this_deals_combat_damage_to_player(),
                Condition::ForAnyPlayer {
                    players: PlayerRef::Triggering,
                    condition: Box::new(Condition::Happened {
                        event: EventFilter::new(EventKind::Attacked)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
                            .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                        window: Window::ThatPlayersLastTurn,
                    }),
                },
                vec![],
                Effect::gain_life(5),
            ))
    };
    // P1's turns 2 and 4, each with an attack or without; P0's life after
    // Avenger's hit on turn 5.
    let life_gained = |attacks: [bool; 2]| {
        let mut s = Scenario::new()
            .permanent(P0, avenger())
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        for (turn, attacks) in [2, 4].into_iter().zip(attacks) {
            s = advance_until(&s, |s| {
                s.turn.number == turn
                    && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
            });
            if attacks {
                s = attack(&s, P1, &[bear], P0);
            }
        }
        s = advance_until(&s, |s| s.turn.number == 5 && s.priority.is_some());
        let before = s.player(P0).life;
        let avenger = s
            .find_on_battlefield(P0, &OracleId::new("test-avenger"))
            .unwrap();
        let s = resolve_stack(&hit_unblocked(&s, avenger));
        s.player(P0).life - before
    };
    assert_eq!(life_gained([true, true]), 5);
    assert_eq!(life_gained([false, true]), 5);
    assert_eq!(life_gained([true, false]), 0, "not their last turn");
    assert_eq!(life_gained([false, false]), 0);
}

/// Rules 613.1b / 603.2: a control change is an event: the opponent
/// gaining control of our permanent triggers "whenever an opponent gains
/// control of a permanent from you"; our gaining control of theirs
/// doesn't; and when our "until end of turn" control of their creature
/// ends (514.2), they gain control of it from us, which does.
#[test]
fn gaining_control_of_a_permanent_is_an_event() {
    let give = CardDefinition::sorcery(OracleId::new("give"), "give", "{0}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::EachOpponent,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .permanent(P0, control_watcher())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, give)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("give"),
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.stack.len(), 1, "the opponent gained control from us");
    assert_eq!(resolve_top(&s).player(P0).life, 21);

    let take = CardDefinition::sorcery(OracleId::new("take"), "take", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .permanent(P0, control_watcher())
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, take)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("take"),
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(cub).unwrap().controller, P0);
    assert!(s.stack.is_empty(), "we gained control: no trigger");
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.stack.is_empty());
    assert_eq!(s.object(cub).unwrap().controller, P1);
    assert_eq!(s.player(P0).life, 21, "it went back to them from us");
}

#[test]
fn a_zone_change_pattern_names_both_zones() {
    // "Whenever a creature card is put into exile from anywhere": about the
    // exiled card, judged in exile (rule 603.6c: not a leaves-the-battlefield
    // ability).
    let watcher = CardDefinition::enchantment(OracleId::new("Exile Watch"), "Exile Watch", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Exile)
                        .object(ObjectFilter::creature()),
                ),
                vec![],
                gain(Amount::Fixed(3)),
            )
            .with_text(
                "Whenever a creature card is put into exile from anywhere, you gain 3 life.",
            ),
        );
    let banish = CardDefinition::sorcery(OracleId::new("Banish"), "Banish", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Exile {
            what: Objects::Target(0),
            until_source_leaves: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, watcher)
        .card_in_hand(P0, banish)
        .build();
    let s = cast_and_resolve(&s, P0, "Exile Watch");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &OracleId::new("Banish")).unwrap();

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

    assert_eq!(s.stack.len(), 1, "the exile triggered");
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Rule 603.2c: "whenever one or more cards leave your graveyard" triggers
/// once for cards leaving at the same time (one instruction), once for
/// each separate instruction, and not for another player's graveyard
/// (rule 108.3: "your" graveyard is the owner's).
#[test]
fn one_or_more_triggers_once_per_simultaneous_event() {
    let watcher = CardDefinition::enchantment(OracleId::new("watcher"), "Graveyard Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
            ),
            vec![],
            gain(Amount::Fixed(1)),
        ));
    let yours = || ObjectFilter::card_in_graveyard().you_control();
    let together = sorcery(
        "Return Together",
        Effect::ReturnToHand(Objects::Matching(yours())),
    );
    let apart = sorcery(
        "Return Apart",
        Effect::Sequence(vec![
            Effect::ReturnToHand(Objects::Matching(yours().named("Forest"))),
            Effect::ReturnToHand(Objects::Matching(yours().named("Bear Cub"))),
        ]),
    );
    let theirs = sorcery(
        "Return Theirs",
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard().opponent_controls(),
        )),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .graveyard(P0, &[FOREST, BEAR_CUB])
        .graveyard(P1, &[FOREST])
        .card_in_hand(P0, together)
        .card_in_hand(P0, apart)
        .card_in_hand(P0, theirs)
        .build();
    let life = s.player(P0).life;
    let settle = |s: &GameState| {
        let mut s = s.clone();
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };

    let once = settle(&cast_and_resolve(&s, P0, "Return Together"));
    assert_eq!(
        once.player(P0).life,
        life + 1,
        "two cards at once: one trigger"
    );

    let twice = settle(&cast_and_resolve(&s, P0, "Return Apart"));
    assert_eq!(
        twice.player(P0).life,
        life + 2,
        "two instructions: two triggers"
    );

    let none = settle(&cast_and_resolve(&s, P0, "Return Theirs"));
    assert_eq!(none.player(P0).life, life, "not your graveyard");
}

/// Rule 603.2c: a "whenever one or more [objects] ..." ability triggers
/// once for simultaneous events, and knows the objects they matched:
/// "whenever one or more creatures you control enter, you gain that much
/// life and put a +1/+1 counter on each of them" sees both tokens made by
/// one instruction, but not a creature that entered on its own.
#[test]
fn one_or_more_knows_the_objects_it_triggered_on() {
    let watcher = CardDefinition::enchantment(OracleId::new("watcher"), "Entry Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(ObjectFilter::creature().you_control())),
            vec![],
            Effect::Sequence(vec![
                gain(Amount::EventAmount),
                Effect::PutCounters {
                    on: Objects::named("them"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        ));
    let soldier = CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1);
    let muster = sorcery("Muster", Effect::create_tokens(soldier, 2));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, muster)
        .build();
    let life = s.player(P0).life;
    let s = cast_and_resolve(&s, P0, "Muster");
    assert_eq!(s.stack.len(), 1, "one trigger for both tokens");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 2, "that many: two");
    let soldiers: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Soldier Token")
        .collect();
    assert_eq!(soldiers.len(), 2);
    for id in soldiers {
        assert_eq!(s.power(id), Some(2), "a counter on each of them");
    }
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2), "not on the creature already there");
}

/// Casts Primary Research and has its enters trigger return `card` from
/// P0's graveyard to the battlefield.
fn reanimate_with_primary_research(s: &GameState, card: &OracleId) -> GameState {
    let s = resolve_top(&cast(
        s,
        P0,
        &PRIMARY_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    let target = s.find_in_graveyard(P0, card).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
    assert!(s.find_on_battlefield(P0, card).is_some());
    s
}

#[test]
fn a_card_put_onto_the_battlefield_from_a_graveyard_leaves_the_graveyard() {
    // Rules 400.7 / 603.10a: a card returned from your graveyard to the
    // battlefield leaves your graveyard: Owlin Historian's "whenever one or
    // more cards leave your graveyard" triggers.
    let s = Scenario::new()
        .battlefield(P0, &[OWLIN_HISTORIAN])
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[PRIMARY_RESEARCH])
        .mana(P0, ManaType::White, 5)
        .build();
    let owl = s.find_on_battlefield(P0, &OWLIN_HISTORIAN).unwrap();
    let s = reanimate_with_primary_research(&s, &BEAR_CUB);
    assert_eq!(s.stack.len(), 1, "Owlin Historian triggered");
    let s = resolve_top(&s);
    assert_eq!(s.power(owl), Some(3));
}

#[test]
fn a_card_leaving_the_graveyard_for_the_battlefield_doesnt_see_itself_leave() {
    // Rule 603.10a: "whenever a card leaves your graveyard" looks back in
    // time: Owlin Historian was in the graveyard, not on the battlefield,
    // so only its enters trigger (surveil) triggers as it returns.
    let s = Scenario::new()
        .graveyard(P0, &[OWLIN_HISTORIAN])
        .hand(P0, &[PRIMARY_RESEARCH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = reanimate_with_primary_research(&s, &OWLIN_HISTORIAN);
    assert_eq!(s.stack.len(), 1, "only the surveil trigger: {:?}", s.stack);
}

// ----- The event's other object (`Objects::TriggeringOther`,
// `GameEvent::related`; rule 603.2).

#[test]
fn the_object_that_became_the_target_rides_along() {
    // Cowardice returns the creature Shock targets before Shock resolves.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[COWARDICE, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "Cowardice triggered");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
}

#[test]
fn the_source_of_the_damage_rides_along() {
    // Belltower Sphinx: Shock's controller mills two.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[BELLTOWER_SPHINX])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let sphinx = s.find_on_battlefield(P1, &BELLTOWER_SPHINX).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(sphinx)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn a_player_who_became_the_target() {
    // Amulet of Safekeeping: Lava Spike aimed at its controller is
    // countered unless its caster pays {1}.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[AMULET_OF_SAFEKEEPING])
        .hand(P0, &[LAVA_SPIKE, LAVA_SPIKE])
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Amulet triggered");
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty(), "countered");
    assert_eq!(s.player(P1).life, 20);
    // Not when its controller targets an opponent.
    let s = Scenario::new()
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .battlefield(P1, &[AMULET_OF_SAFEKEEPING])
        .hand(P1, &[LAVA_SPIKE])
        .build();
    let s = cast(
        &s,
        P1,
        &LAVA_SPIKE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn the_activated_ability_rides_along() {
    // Kurkesh copies the ability of an artifact (Chandra's Regulator's
    // draw), paying {R}.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[KURKESH_ONAKKE_ANCIENT, CHANDRAS_REGULATOR, MOUNTAIN])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let regulator = s.find_on_battlefield(P0, &CHANDRAS_REGULATOR).unwrap();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let in_hand = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let draw = ability_index(&s, regulator, "Draw a card");
    let mut payment = Payment::tap(&[land]);
    payment.additional = vec![AdditionalCost::Discard(in_hand)];
    let s = activate(&s, P0, regulator, draw, vec![], payment).unwrap();
    assert_eq!(s.stack.len(), 2, "Kurkesh triggered");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "the copy is on the stack");
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn the_next_spell_or_loyalty_ability_is_copied() {
    // Repeated Reverberation: the next instant cast this turn is copied twice
    // (a delayed trigger about that spell).
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 5)
        .hand(P0, &[REPEATED_REVERBERATION, LAVA_SPIKE])
        .build();
    let s = cast(
        &s,
        P0,
        &REPEATED_REVERBERATION,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 11);
}

// ----- What caused an event (rule 603.2): the controller of the spell or
// ability being resolved.

#[test]
fn a_discard_caused_by_an_opponents_spell() {
    // Rule 701.9a: Seeker's Folly makes P1 discard Guerrilla Tactics, which
    // then deals 4 damage.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[SEEKERS_FOLLY])
        .hand(P1, &[GUERRILLA_TACTICS, FOREST])
        .build();
    let s = cast_mode(
        &s,
        P0,
        &SEEKERS_FOLLY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack.len(), 1, "Guerrilla Tactics triggered");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 16);
}

#[test]
fn a_discard_not_caused_by_an_opponent() {
    // Discarding it as a cost is caused by no opponent's spell.
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[CHANDRAS_REGULATOR, MOUNTAIN])
        .hand(P0, &[GUERRILLA_TACTICS])
        .library(P0, &[FOREST])
        .build();
    let regulator = s.find_on_battlefield(P0, &CHANDRAS_REGULATOR).unwrap();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let tactics = s.find_in_hand(P0, &GUERRILLA_TACTICS).unwrap();
    let draw = ability_index(&s, regulator, "Draw a card");
    let mut payment = Payment::tap(&[land]);
    payment.additional = vec![AdditionalCost::Discard(tactics)];
    let s = activate(&s, P0, regulator, draw, vec![], payment).unwrap();
    assert_eq!(s.stack.len(), 1, "only the draw ability");
}

#[test]
fn a_land_put_into_a_graveyard_by_an_opponents_ability() {
    // Sacred Ground returns the land an opponent's Field of Ruin destroyed.
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[FIELD_OF_RUIN])
        .battlefield(P1, &[SACRED_GROUND, FIELD_OF_RUIN])
        .build();
    let mine = s.find_on_battlefield(P0, &FIELD_OF_RUIN).unwrap();
    let theirs = s.find_on_battlefield(P1, &FIELD_OF_RUIN).unwrap();
    let destroy = ability_index(&s, mine, "Destroy target nonbasic land");
    let s = activate(
        &s,
        P0,
        mine,
        destroy,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Sacred Ground triggered");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &FIELD_OF_RUIN).is_some());
    // P0's own Field of Ruin, sacrificed as a cost, isn't P1's.
    assert!(s.find_on_battlefield(P0, &FIELD_OF_RUIN).is_none());
}

#[test]
fn when_you_lose_control_of_the_source() {
    // Rules 603.7e / 603.10d: Seraph blocks and kills an attacker, which
    // returns under its controller's control at the end step; when Seraph
    // leaves the battlefield, the creature is sacrificed.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SERAPH, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNSUMMON])
        .build();
    let seraph = s.find_on_battlefield(P0, &SERAPH).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, seraph, bear);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(seraph)],
        Payment::tap(&[island]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the delayed trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn a_delayed_whenever_about_the_object_it_was_created_about() {
    // Rule 603.7c: Hunter's Insight's delayed trigger watches its target
    // only: the Bear Cub's combat damage draws two, the Elves' nothing.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[HUNTERS_INSIGHT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = cast(
        &s,
        P0,
        &HUNTERS_INSIGHT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear, elves], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "one trigger, for the Bear Cub");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn a_count_of_events_for_that_player() {
    // Rules 608.2c / 700.1: "each player shuffles their hand into their
    // library, then draws that many cards": for each player, the cards they
    // own moved this way ("that player" bound in the event pattern).
    let reshuffle = CardDefinition::sorcery(OracleId::new("test-reshuffle"), "Reshuffle", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_hand()),
                    position: LibraryPosition::Shuffled,
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::CountEvents {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .with(EventPredicate::To(FilterZone::Library))
                                .object(
                                    ObjectFilter::in_zone(FilterZone::Any)
                                        .owned_by(ControllerFilter::ThatPlayer),
                                ),
                            window: Window::ThisResolution,
                        },
                    }),
                },
            ]),
        );
    let s = Scenario::new()
        .card_in_hand(P0, reshuffle)
        .hand(P0, &[FOREST, FOREST])
        .hand(P1, &[ISLAND, ISLAND, ISLAND])
        .build();
    let spell = s.find_in_hand_named(P0, "Reshuffle").unwrap();
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Rules 603.2 / 700.1: "whenever one or more counters are put on a
/// creature you control, if it's the first time counters have been put on
/// that creature this turn" counts events about each creature on its own
/// (`EventPredicate::NthAboutObject`): a +1/+1 and a trample counter put on
/// one creature trigger it once, a counter put on another creature at the
/// same time triggers it for that one, and later counters on either don't.
#[test]
fn the_first_event_about_each_object_this_turn() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-first-counters"), "Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::CountersPut)
                        .object(ObjectFilter::creature().you_control())
                        .with(EventPredicate::NthAboutObject(1)),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more counters are put on a creature you control, if it's the first time counters have been put on that creature this turn, you gain 1 life."),
        );
    let counters = |name: &str| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::Named("trample".into()),
                    count: Amount::Fixed(1),
                },
                Effect::PutCounters {
                    on: Objects::Target(1),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
    };
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, counters("Counters A"))
        .card_in_hand(P0, counters("Counters B"))
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let a = s.find_in_hand_named(P0, "Counters A").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            a,
            vec![Target::Object(bear), Target::Object(lions)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 2, "once for the bear, once for the lions");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
    let b = s.find_in_hand_named(P0, "Counters B").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            b,
            vec![Target::Object(lions), Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty(), "not the first time for either");
}

fn costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, cost).spell(vec![], Effect::Sequence(vec![]))
}

fn expender(n: u32) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("expender"), "Expender", "{0}").with_ability(
        Ability::triggered(Trigger::expend(Who::You, n), vec![], Effect::gain_life(1))
            .with_text("Whenever you expend N, you gain 1 life."),
    )
}

/// Rule 700.14: a player expends N as the mana they spent to cast spells
/// this turn goes from below N to N or more while paying a spell's cost:
/// once a turn (the total only grows), and only by mana spent on spells.
#[test]
fn expend_triggers_once_as_the_mana_spent_on_spells_reaches_n() {
    let s = Scenario::new()
        .permanent(P0, expender(4))
        .card_in_hand(P0, costing("Two A", "{2}"))
        .card_in_hand(P0, costing("Three", "{3}"))
        .card_in_hand(P0, costing("Two B", "{2}"))
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
    };
    let s = cast_named(&s, "Two A");
    assert_eq!(s.stack.len(), 1, "2 mana spent: not yet 4");
    let s = resolve_top(&s);
    let s = cast_named(&s, "Three");
    assert_eq!(s.stack.len(), 2, "2 then 5: expended 4");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
    let s = cast_named(&s, "Two B");
    assert_eq!(s.stack.len(), 1, "already past 4 this turn");
}

/// Rule 700.14: only the expending player's own spells count, and a spell
/// cast without spending mana spends none.
#[test]
fn expend_counts_only_mana_spent_by_that_player() {
    let s = Scenario::new()
        .permanent(P0, expender(1))
        .card_in_hand(P0, costing("Free", "{0}"))
        .card_in_hand(P1, costing("Theirs", "{1}"))
        .card_in_hand(P0, costing("One", "{1}"))
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let free = s.find_in_hand_named(P0, "Free").unwrap();
    let s = cast_from(&s, P0, free, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "no mana spent");
    // The opponent responds, spending mana on their own spell.
    let s = act(&s, GameAction::pass(P0));
    let theirs = s.find_in_hand_named(P1, "Theirs").unwrap();
    let s = cast_from(&s, P1, theirs, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "their mana isn't yours");
    let s = resolve_top(&resolve_top(&s));
    let one = s.find_in_hand_named(P0, "One").unwrap();
    let s = cast_from(&s, P0, one, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "your first mana spent on a spell: expend 1"
    );
}

/// "Whenever one or more creatures you control leave the battlefield
/// without dying, you gain 1 life."
fn exit_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("watcher"), "Exit Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::leaves_battlefield_without_dying(
                ObjectFilter::creature().you_control(),
            )),
            vec![],
            gain(Amount::Fixed(1)),
        ),
    )
}

/// Rules 700.4 / 603.2c: "whenever one or more creatures you control leave
/// the battlefield without dying" is one pattern (`EventPredicate::Not`
/// of a move to a graveyard): returning two creatures to hand at once
/// triggers it once, exiling them triggers it, destroying them doesn't,
/// and a destruction replaced by exile does (the creature didn't die).
#[test]
fn leaving_the_battlefield_without_dying() {
    let mine = || ObjectFilter::creature().you_control();
    let destroy = || sorcery("Destroy All", Effect::Destroy(Objects::Matching(mine())));
    let settle = |s: &GameState| {
        let mut s = s.clone();
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = Scenario::new()
        .permanent(P0, exit_watcher())
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            sorcery(
                "Bounce All",
                Effect::ReturnToHand(Objects::Matching(mine())),
            ),
        )
        .card_in_hand(
            P0,
            sorcery("Exile All", Effect::exile(Objects::Matching(mine()))),
        )
        .card_in_hand(P0, destroy())
        .build();
    let life = s.player(P0).life;

    let bounced = cast_and_resolve(&s, P0, "Bounce All");
    assert_eq!(bounced.stack.len(), 1, "two creatures at once: one trigger");
    assert_eq!(settle(&bounced).player(P0).life, life + 1);

    let exiled = settle(&cast_and_resolve(&s, P0, "Exile All"));
    assert_eq!(exiled.player(P0).life, life + 1, "exile isn't dying");

    let destroyed = cast_and_resolve(&s, P0, "Destroy All");
    assert!(destroyed.stack.is_empty(), "dying doesn't trigger it");
    assert_eq!(destroyed.player(P0).life, life);

    // Rule 614.6: a creature that would die but is exiled instead never
    // went to a graveyard.
    let rest = CardDefinition::enchantment(OracleId::new("rest"), "Rest", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any),
            },
            instead: Instead::Exile,
        }),
    );
    let s = Scenario::new()
        .permanent(P0, exit_watcher())
        .permanent(P1, rest)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, destroy())
        .build();
    let replaced = settle(&cast_and_resolve(&s, P0, "Destroy All"));
    assert_eq!(
        replaced.player(P0).life,
        life + 1,
        "exiled instead of dying"
    );
}

/// "Whenever you activate an ability that targets a creature or player,
/// you gain 1 life."
fn targeting_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Aim Watcher"), "Aim Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::Targets {
                        objects: Some(ObjectFilter::creature()),
                        players: Some(Who::Any),
                    }),
            ),
            vec![],
            Effect::gain_life(1),
        ),
    )
}

/// Rule 115.1: "an ability that targets a creature or player" is judged by
/// the targets it was activated with: a player or a creature, not a card
/// in a graveyard; a mana ability has no targets (605.1a).
#[test]
fn an_ability_that_targets_a_creature_or_player() {
    let robber = CardDefinition::creature(
        OracleId::new("Grave Robber"),
        "Grave Robber",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    ));
    let s = Scenario::new()
        .permanent(P0, targeting_watcher())
        .permanent(P0, robber)
        .battlefield(P0, &[PRODIGAL_PYROMANCER, LLANOWAR_ELVES])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let pyro = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ping = |t| activate(&s, P0, pyro, 0, vec![t], Payment::from_pool()).unwrap();
    assert_eq!(ping(Target::Player(P1)).stack.len(), 2, "a player");
    assert_eq!(ping(Target::Object(bear)).stack.len(), 2, "a creature");
    let robber = s.find_on_battlefield_named(P0, "Grave Robber").unwrap();
    let card = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let robbed = activate(
        &s,
        P0,
        robber,
        0,
        vec![Target::Object(card)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(robbed.stack.len(), 1, "a creature card isn't a creature");
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let tapped = activate(&s, P0, elves, 0, vec![], Payment::from_pool()).unwrap();
    assert!(tapped.stack.is_empty(), "a mana ability");
}

/// Rule 115.1: a spell cast "that targets a creature you control" (the
/// same predicate on `SpellCast`).
#[test]
fn a_spell_that_targets_a_creature_you_control() {
    let watcher = CardDefinition::enchantment(OracleId::new("Heroic"), "Heroic", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::cast(Who::You, ObjectFilter::spell()).with(
                EventPredicate::Targets {
                    objects: Some(ObjectFilter::creature().you_control()),
                    players: None,
                },
            )),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bolt = |t| cast(&s, P0, &LIGHTNING_BOLT, vec![t], Payment::from_pool());
    assert_eq!(bolt(Target::Object(bear)).stack.len(), 2);
    assert_eq!(bolt(Target::Player(P1)).stack.len(), 1, "players: None");
}

/// "Whenever an Aura you control becomes attached to a nonland permanent
/// an opponent controls with mana value less than or equal to that Aura's
/// mana value, destroy that Aura."
fn aura_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Aura Watcher"), "Aura Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameAttached)
                    .object(
                        ObjectFilter::permanent()
                            .except(ObjectFilter::permanent().with_type(CardType::Land))
                            .opponent_controls(),
                    )
                    .source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Aura")
                            .you_control(),
                    )
                    .with(EventPredicate::ManaValueAtMostSources),
            ),
            vec![],
            Effect::Destroy(Objects::TriggeringOther),
        ),
    )
}

/// Rules 202.3 / 603.2: the attached permanent's mana value is compared with
/// the Aura's as the event happens, and "that Aura" is the event's other
/// object.
#[test]
fn an_aura_attached_to_a_permanent_with_lesser_mana_value() {
    let three =
        CardDefinition::creature(OracleId::new("Three"), "Three", "{2}{G}", &["Bear"], 3, 3);
    let s = Scenario::new()
        .permanent(P0, aura_watcher())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, three)
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 2)
        .build();
    let two = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let three = s.find_on_battlefield_named(P1, "Three").unwrap();
    let enchant = |t| {
        let s = resolve_top(&cast(&s, P0, &PACIFISM, vec![t], Payment::from_pool()));
        advance_until(&s, |s| s.stack.is_empty())
    };
    let equal = enchant(Target::Object(two));
    assert!(
        equal.find_in_graveyard(P0, &PACIFISM).is_some(),
        "mana value 2 <= 2: the trigger destroyed that Aura"
    );
    let greater = enchant(Target::Object(three));
    assert!(
        greater.find_on_battlefield(P0, &PACIFISM).is_some(),
        "3 > 2"
    );
}

/// Rule 122.6: "a +1/+1 counter was put on a permanent under your control
/// this turn" is judged as the counter was put: giving the permanent away
/// afterwards changes nothing (Fairgrounds Trumpeter's ruling).
#[test]
fn counters_put_on_a_permanent_you_controlled_then() {
    let pump = CardDefinition::sorcery(OracleId::new("test-pump"), "Pump", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[FAIRGROUNDS_TRUMPETER, GRIZZLY_BEARS])
        .battlefield(P1, &[FAIRGROUNDS_TRUMPETER])
        .card_in_hand(P0, pump)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &FAIRGROUNDS_TRUMPETER).unwrap();
    let theirs = s.find_on_battlefield(P1, &FAIRGROUNDS_TRUMPETER).unwrap();
    let card = s.find_in_hand_named(P0, "Pump").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::default())
            .build(),
    ));
    let s = give_away(&s, P0, bears);
    let mut s = advance_until(&s, |s| s.turn.step == Step::End);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(mine), 1, "under P0's control as it was put");
    assert_eq!(counters(theirs), 0, "P1 controls it only now");
}

/// Rules 700.1 / 400.7 / 120.1: "the number of different sources you
/// controlled that dealt damage this turn" counts each source once however
/// often it dealt damage, a spell too, by who controlled it as it dealt the
/// damage: a source given away afterwards still counts, an opponent's
/// doesn't.
#[test]
fn counting_the_different_sources_you_controlled_that_dealt_damage() {
    let pinger = |id: &str| {
        CardDefinition::artifact(OracleId::new(id), id, "{0}").with_ability(
            Ability::activated(vec![], vec![TargetSpec::player()], Effect::damage(1, 0))
                .with_text("{0}: This deals 1 damage to target player."),
        )
    };
    let count = sorcery(
        "Count Sources",
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::CountDistinct {
                event: EventFilter::new(EventKind::DamageDealt)
                    .with(EventPredicate::SourceControlledThen(Who::You)),
                window: Window::ThisTurn,
                role: EventRole::Source,
            },
        },
    );
    let s = Scenario::new()
        .permanent(P0, pinger("Mine"))
        .permanent(P0, pinger("Given"))
        .permanent(P1, pinger("Theirs"))
        .hand(P0, &[SHOCK, HARMLESS_OFFERING])
        .card_in_hand(P0, count)
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Mine").unwrap();
    let given = s.find_on_battlefield_named(P0, "Given").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    let ping = |s: &GameState, p, source| {
        let foe = if p == P0 { P1 } else { P0 };
        resolve_top(
            &activate(
                s,
                p,
                source,
                0,
                vec![Target::Player(foe)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    // "Mine" twice, "Given" once (then given away), Shock once.
    let s = ping(&ping(&s, P0, mine), P0, mine);
    let s = ping(&s, P0, given);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = give_away(&s, P0, given);
    // The opponent pings with theirs (P0 passes priority on an empty stack).
    let s = act(&s, GameAction::pass(P0));
    let s = activate(
        &s,
        P1,
        theirs,
        0,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let life = s.player(P0).life;
    let card = s.find_in_hand_named(P0, "Count Sources").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, life + 3, "Mine, Given and Shock");
}

/// Rules 700.1 / 603.10: looking back at damage dealt, its source is judged
/// as it was when it dealt the damage: "red sources you controlled dealt 4
/// or more noncombat damage this turn" counts a red source that has since
/// become blue, and not a blue one that has since become red (Temple of
/// Power's ruling).
#[test]
fn damage_dealt_is_judged_by_its_source_as_it_dealt_it() {
    let pinger = |name: &str, color: Color, becomes: Color| {
        let cost = if color == Color::Red { "{R}" } else { "{U}" };
        CardDefinition::creature(OracleId::new(name), name, cost, &["Shaman"], 1, 1)
            .with_ability(
                Ability::activated(
                    vec![],
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(2),
                    },
                )
                .with_text("ping"),
            )
            .with_ability(
                Ability::activated(
                    vec![],
                    vec![],
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_colors: Some(vec![becomes]),
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                )
                .with_text("paint"),
            )
    };
    let check = sorcery(
        "Check",
        gain_if(
            Condition::AmountAtLeast {
                amount: Amount::SumEvents {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .with(EventPredicate::Combat(false))
                        .with(EventPredicate::SourceControlledThen(Who::You))
                        .source(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
                    window: Window::ThisTurn,
                },
                n: 4,
            },
            1,
        ),
    );
    let run = |color: Color, becomes: Color| {
        let s = Scenario::new()
            .permanent(P0, pinger("Pinger", color, becomes))
            .card_in_hand(P0, check.clone())
            .build();
        let id = s.find_on_battlefield_named(P0, "Pinger").unwrap();
        let go = |s: &GameState, text: &str| {
            let index = ability_index(s, id, text);
            resolve_top(&activate(s, P0, id, index, vec![], Payment::default()).unwrap())
        };
        let s = go(&go(&go(&s, "ping"), "ping"), "paint");
        assert_eq!(s.player(P1).life, 16);
        cast_and_resolve(&s, P0, "Check").player(P0).life
    };
    assert_eq!(
        run(Color::Red, Color::Blue),
        21,
        "red as it dealt the damage"
    );
    assert_eq!(
        run(Color::Blue, Color::Red),
        20,
        "blue as it dealt the damage"
    );
}

/// Rules 508.1b / 700.1: "each player this creature attacked this turn":
/// the player an attacker was declared attacking is recorded with it, so a
/// filter can pair "this creature" with "that player" (another attacker
/// attacking the player doesn't count).
#[test]
fn each_player_this_creature_attacked_this_turn() {
    let raider = || {
        CardDefinition::creature(
            OracleId::new("Test Raider"),
            "Test Raider",
            "{1}",
            &["Human"],
            1,
            1,
        )
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::If {
                    condition: Condition::Happened {
                        event: EventFilter::new(EventKind::Attacked)
                            .with(EventPredicate::Object(ObjectFilter::attached_self()))
                            .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    },
                    then: Box::new(Effect::LoseLife {
                        player: PlayerRef::ThatPlayer,
                        amount: Amount::Fixed(1),
                    }),
                    otherwise: None,
                }),
            },
        ))
    };
    let run = |raider_attacks: bool| {
        let s = Scenario::new()
            .permanent(P0, raider())
            .battlefield(P0, &[BEAR_CUB])
            .build();
        let me = s.find_on_battlefield_named(P0, "Test Raider").unwrap();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let attackers = if raider_attacks {
            vec![me, bear]
        } else {
            vec![bear]
        };
        let s = attack(&s, P0, &attackers, P1);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
        });
        let before = (s.player(P0).life, s.player(P1).life);
        let s = resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap());
        (before.0 - s.player(P0).life, before.1 - s.player(P1).life)
    };
    assert_eq!(run(true), (0, 1), "it attacked P1 only");
    assert_eq!(run(false), (0, 0), "only the bear attacked");
}

/// Rules 601.2i / 700.1: "if you've cast another spell named [this] this
/// game": spells cast are kept for the whole game, so a spell cast two
/// turns ago still counts; the spell itself doesn't ("another").
#[test]
fn rule_601_2i_spells_cast_this_game_are_kept_all_game() {
    let sun = || {
        CardDefinition::sorcery(OracleId::new("test-sun"), "Test Sun", "{0}").spell(
            vec![],
            Effect::If {
                condition: Condition::Happened {
                    event: EventFilter::cast(
                        Who::You,
                        ObjectFilter::spell().named("Test Sun").other(),
                    ),
                    window: Window::ThisGame,
                },
                then: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(10),
                }),
                otherwise: Some(Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                })),
            },
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, sun())
        .card_in_hand(P0, sun())
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let first = s.find_in_hand_named(P0, "Test Sun").unwrap();
    let s = resolve_top(&cast_from(&s, P0, first, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21, "no other one yet");
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    let second = s.find_in_hand_named(P0, "Test Sun").unwrap();
    let s = resolve_top(&cast_from(&s, P0, second, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 31, "the first, two turns ago");
}

/// A sorcery or an instant that deals `n` damage to any target.
fn burn(name: &str, sorcery: bool, n: i32) -> CardDefinition {
    let id = OracleId::new(name);
    let card = if sorcery {
        CardDefinition::sorcery(id, name, "{0}")
    } else {
        CardDefinition::instant(id, name, "{0}")
    };
    card.spell(vec![TargetSpec::any_target()], Effect::damage(n, 0))
}

fn cast_named(s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .player(p)
        .hand
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == name)
        .unwrap();
    cast_from(s, p, card, targets, Payment::default()).unwrap()
}

/// Rule 608.2h: "[it] deals 4 damage to the controller of the last spell
/// that dealt damage to you this turn": the latest such event's source, gone
/// by then, as it last existed.
#[test]
fn the_last_spell_that_dealt_damage_to_you() {
    let last = || Objects::InEvents {
        event: Box::new(
            EventFilter::player_dealt_damage(Who::You, None)
                .source(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                )
                .latest(),
        ),
        window: Window::ThisTurn,
        role: EventRole::Source,
    };
    let answer = CardDefinition::instant(OracleId::new("test-answer"), "Test Answer", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call("spell", last()),
            Effect::damage(
                4,
                PlayerRef::ControllerOf(mtg_engine::effect::That::Called("spell".into())),
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, burn("Test Own Burn", false, 1))
        .card_in_hand(P0, answer.clone())
        .card_in_hand(P0, answer)
        .card_in_hand(P1, burn("Test Burn", false, 2))
        .build();
    // Nothing has dealt damage: nobody is dealt any.
    let none = resolve_top(&cast_named(&s, P0, "Test Answer", vec![]));
    assert_eq!((none.player(P0).life, none.player(P1).life), (20, 20));

    let s = cast_named(&s, P0, "Test Own Burn", vec![Target::Player(P0)]);
    let own = resolve_top(&s);
    let own = resolve_top(&cast_named(&own, P0, "Test Answer", vec![]));
    assert_eq!((own.player(P0).life, own.player(P1).life), (15, 20));

    // The opponent's resolves first; the last one is then P0's own.
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Test Burn", vec![Target::Player(P0)]);
    let theirs = resolve_top(&s);
    let answered = resolve_top(&cast_named(&theirs, P0, "Test Answer", vec![]));
    assert_eq!(
        (answered.player(P0).life, answered.player(P1).life),
        (18, 16)
    );
    let both = resolve_top(&theirs);
    let both = resolve_top(&cast_named(&both, P0, "Test Answer", vec![]));
    assert_eq!((both.player(P0).life, both.player(P1).life), (13, 20));
}

/// Rules 608.2d / 608.2h: "the damage dealt by one of those sorcery spells":
/// the controller chooses among the spells cast this turn, gone or not.
#[test]
fn damage_dealt_by_one_of_the_spells_cast_this_turn() {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let answer = CardDefinition::instant(OracleId::new("test-answer"), "Test Answer", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseOneOf(Objects::InEvents {
                event: Box::new(EventFilter::cast(
                    Who::Any,
                    ObjectFilter::spell().with_type(CardType::Sorcery),
                )),
                window: Window::ThisTurn,
                role: EventRole::Object,
            })
            .named("spell"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(mtg_engine::effect::That::Called(
                    "spell".into(),
                ))),
                amount: Amount::Half {
                    of: Box::new(Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .source(any().among(Objects::named("spell"))),
                        window: Window::ThisTurn,
                    }),
                    round_up: false,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P1, burn("Test Small Burn", true, 3))
        .card_in_hand(P1, burn("Test Big Burn", true, 7))
        .card_in_hand(P1, burn("Test Instant Burn", false, 5))
        .card_in_hand(P0, answer)
        .build();
    let mut s = s;
    for name in ["Test Small Burn", "Test Big Burn", "Test Instant Burn"] {
        s = resolve_top(&cast_named(&s, P1, name, vec![Target::Player(P0)]));
    }
    assert_eq!(s.player(P0).life, 5);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_named(&s, P0, "Test Answer", vec![]));
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2, "the sorceries only");
    let names: Vec<String> = candidates
        .iter()
        .map(|id| s.last_known_object(*id).unwrap().card.name.to_string())
        .collect();
    assert_eq!(names, ["Test Small Burn", "Test Big Burn"]);
    let s = choose(&s, P0, vec![candidates[1]]);
    assert_eq!(s.player(P1).life, 17, "half of 7, rounded down");
}

/// Rule 602.2b: "destroy all creatures tapped this turn to pay for its
/// abilities": the source of a tapping is the permanent whose cost it paid.
#[test]
fn creatures_tapped_to_pay_for_a_permanents_abilities_are_known() {
    let machine = CardDefinition::artifact(OracleId::new("test-machine"), "Machine", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().events_this_turn(
                    EventFilter::new(EventKind::Tapped)
                        .source(ObjectFilter::in_zone(FilterZone::Any).among(Objects::This)),
                    EventRole::Object,
                ),
            )),
        ));
    let s = Scenario::new()
        .permanent(P0, machine)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let it = s.find_on_battlefield_named(P0, "Machine").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![bear])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, it, 0, vec![], payment).unwrap());
    let s = resolve_top(&activate(&s, P0, it, 1, vec![], Payment::default()).unwrap());
    assert!(s.object(bear).is_none());
    assert_eq!(
        s.battlefield
            .iter()
            .filter(|id| face_name(&s, **id) == "Bear Cub")
            .count(),
        2
    );
}

/// "[Creatures] it has dealt damage to this game": what a card in the game
/// asks about the whole game is kept as long (rule 700.1), not only this
/// turn's.
#[test]
fn damage_dealt_this_game_is_remembered_when_a_card_asks() {
    let fallen = CardDefinition::creature(
        OracleId::new("test-fallen"),
        "Fallen",
        "{0}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::when(
            Condition::Happened {
                event: EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::in_zone(FilterZone::Any).among(Objects::This))
                    .by(Who::Opponent),
                window: Window::ThisGame,
            },
            Effect::damage(1, PlayerRef::EachOpponent),
        ),
    ));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, fallen)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let it = s.find_on_battlefield_named(P0, "Fallen").unwrap();
    let after_upkeep = |turn: u32| {
        move |s: &GameState| s.turn.number == turn && s.turn.step == Step::PrecombatMain
    };
    let hit = advance_until(&attack(&s, P0, &[it], P1), |s| {
        s.turn.step == Step::PostcombatMain
    });
    assert_eq!(hit.player(P1).life, 18);
    assert_eq!(advance_until(&hit, after_upkeep(5)).player(P1).life, 16);
    let quiet = attack(&s, P0, &[], P1);
    assert_eq!(advance_until(&quiet, after_upkeep(5)).player(P1).life, 20);
}

/// "Whenever you discard one or more cards at random, select one or more
/// targets at random, choose one or more modes at random, flip one or more
/// coins, or roll one or more dice": rules 701.9b, 115.1, 700.2b, 705.2,
/// 706.1 and 603.2c: once for each, however many cards, coins or dice.
#[test]
fn rule_603_2c_what_a_player_has_chosen_at_random() {
    let trigger = Trigger::AnyOf(vec![
        Trigger::OneOrMore(EventFilter::chose_at_random(Who::You)),
        Trigger::OneOrMore(EventFilter::flipped_coins(Who::You)),
        Trigger::rolls_dice(Who::You),
    ]);
    let gambler = CardDefinition::enchantment(OracleId::new("Gambler"), "Gambler", "{0}")
        .with_ability(Ability::triggered(trigger, vec![], Effect::gain_life(1)));
    let base = |ability: Ability| {
        Scenario::new()
            .permanent(P0, gambler.clone())
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("Device"), "Device", "{0}")
                    .with_ability(ability.with_text("go")),
            )
            .hand(P0, &[FOREST, FOREST, BEAR_CUB])
            .hand(P1, &[FOREST, FOREST])
            .build()
    };
    // How often the gambler triggered by the time the device's ability has
    // resolved.
    let triggered = |costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect| {
        let s = base(Ability::activated(costs, targets, effect));
        let device = s.find_on_battlefield_named(P0, "Device").unwrap();
        let s = activate(&s, P0, device, 0, vec![], Payment::default()).unwrap();
        resolve_stack(&s).player(P0).life - 20
    };
    let nothing = || Effect::gain_life(0);
    let discards = |player, count| Effect::DiscardAtRandom {
        player,
        count: Amount::Fixed(count),
    };
    assert_eq!(
        triggered(vec![], vec![], discards(PlayerRef::Controller, 2)),
        1
    );
    assert_eq!(
        triggered(vec![], vec![], discards(PlayerRef::Controller, 0)),
        0
    );
    assert_eq!(
        triggered(vec![], vec![], discards(PlayerRef::EachOpponent, 2)),
        0,
        "the opponent discards"
    );
    assert_eq!(
        triggered(vec![Cost::DiscardCardsAtRandom(2)], vec![], nothing()),
        1
    );
    assert_eq!(triggered(vec![Cost::DiscardHand], vec![], nothing()), 0);
    assert_eq!(
        triggered(
            vec![],
            vec![TargetSpec::any_target().at_random()],
            nothing()
        ),
        1
    );
    assert_eq!(triggered(vec![], vec![], Effect::flip_coins(3)), 1);
    assert_eq!(triggered(vec![], vec![], Effect::roll_die(6, vec![])), 1);
    // Rule 700.2b: a mode chosen at random as its ability is put on the
    // stack; one its controller chooses isn't.
    for (at_random, times) in [(true, 1), (false, 0)] {
        let modes = vec![(vec![], nothing()), (vec![], nothing())];
        let mut ability = Ability::triggered_modal(Trigger::this_enters(), None, modes, false);
        if at_random {
            ability = ability.modes_at_random();
        }
        let s = Scenario::new()
            .permanent(P0, gambler.clone())
            .card_in_hand(
                P0,
                CardDefinition::artifact(OracleId::new("Device"), "Device", "{0}")
                    .with_ability(ability),
            )
            .build();
        let card = s.find_in_hand_named(P0, "Device").unwrap();
        let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        if !at_random {
            s = option(&s, P0, 0);
        }
        assert_eq!(resolve_stack(&s).player(P0).life - 20, times);
    }
}

/// Rule 701.9b: "discards a creature card at random" picks among the
/// creature cards only, and discards nothing when there is none.
#[test]
fn rule_701_9b_a_card_of_a_kind_discarded_at_random() {
    let ragged = |hand: &[OracleId]| {
        let spell = sorcery(
            "test-ragged",
            Effect::DiscardMatchingAtRandom {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                count: Amount::Fixed(1),
            },
        );
        let s = Scenario::new()
            .card_in_hand(P0, spell)
            .hand(P1, hand)
            .build();
        let card = s.find_in_hand_named(P0, "test-ragged").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = ragged(&[FOREST, BEAR_CUB, FOREST]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::ChoseAtRandom {
            player: P1,
            what: RandomChoice::Discard
        }
    )));
    let s = ragged(&[FOREST, FOREST]);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// "For each spell or ability that caused one or more players to guess or to
/// group cards or permanents into a pile this turn" (rules 700.3, 608.2d):
/// a spell counts once, however many piles and guesses it asks for, and not
/// at all for doing neither.
#[test]
fn rule_700_3_spells_that_made_piles_or_had_a_player_guess() {
    use mtg_engine::effect::{CardDestination, CardSource};
    let piles = || {
        Effect::separate_piles(
            CardSource::TopOfLibrary(2),
            PlayerRef::EachOpponent,
            CardDestination::Hand,
            CardDestination::Graveyard,
        )
    };
    let guess = || {
        Effect::guesses(
            PlayerRef::EachOpponent,
            Condition::YourTurn,
            gain(Amount::Fixed(0)),
            gain(Amount::Fixed(0)),
        )
    };
    let counted = |spells: Vec<Effect>| {
        let mut scenario = Scenario::new().unknown_library(P0, 20);
        let names: Vec<String> = (0..spells.len()).map(|i| format!("Spell {i}")).collect();
        for (name, effect) in names.iter().zip(spells) {
            scenario = scenario.card_in_hand(P0, sorcery(name, effect));
        }
        let mut s = scenario
            .card_in_hand(
                P0,
                sorcery(
                    "Tally",
                    gain(Amount::count_this_turn(EventFilter::guessed_or_made_piles())),
                ),
            )
            .build();
        for name in names.iter().map(String::as_str).chain(["Tally"]) {
            let card = s.find_in_hand_named(P0, name).unwrap();
            s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
            while let Some(d) = s.pending.clone() {
                s = match &d {
                    Decision::EffectChoice {
                        player,
                        choice: EffectChoice::SeparatePiles { cards, .. },
                    } => choose(&s, *player, cards[..1].to_vec()),
                    d => option(&s, d.player(), 0),
                };
            }
        }
        s.player(P0).life - 20
    };
    assert_eq!(counted(vec![Effect::draw(1)]), 0);
    assert_eq!(counted(vec![piles()]), 1);
    assert_eq!(counted(vec![guess()]), 1);
    assert_eq!(
        counted(vec![Effect::seq(vec![piles(), guess(), piles()])]),
        1
    );
    assert_eq!(counted(vec![piles(), guess(), Effect::draw(1)]), 2);
    // Rule 406.3: a face-down pile an instruction exiles and shuffles.
    let shuffled = Effect::seq(vec![
        Effect::ExileFaceDown(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(3)),
        }),
        Effect::ShufflePile(Objects::LastMoved),
    ]);
    assert_eq!(counted(vec![shuffled]), 1);
}

/// Rule 602.1: "you've activated an ability of a card in a graveyard this
/// turn" looks at where the source was as the ability was activated: a cost
/// that exiles it doesn't matter, nor does where the card is later; an
/// ability of a permanent isn't one.
#[test]
fn an_ability_activated_of_a_card_in_a_graveyard() {
    let ghoul = || {
        CardDefinition::creature(OracleId::new("Ghoul"), "Ghoul", "{1}", &["Zombie"], 1, 1)
            .with_ability(Ability::unearth("{0}"))
            .with_ability(Ability::encore("{0}"))
            .with_ability(
                Ability::activated(vec![], vec![], Effect::gain_life(1))
                    .with_text("{0}: You gain 1 life."),
            )
    };
    let activated = |s: &GameState, player| {
        s.evaluate_amount(
            &Amount::count_this_turn(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .from(FilterZone::Graveyard),
            ),
            player,
            None,
        )
    };
    let s = Scenario::new()
        .permanent(P0, ghoul())
        .card_in_graveyard(P0, ghoul())
        .build();
    let permanent = s.find_on_battlefield_named(P0, "Ghoul").unwrap();
    let card = s.find_in_graveyard_named(P0, "Ghoul").unwrap();
    let use_of = |source, text: &str| {
        let i = ability_index(&s, source, text);
        resolve_top(&activate(&s, P0, source, i, vec![], Payment::default()).unwrap())
    };
    assert_eq!(activated(&use_of(permanent, "gain 1 life"), P0), 0);
    for keyword in ["Unearth", "Encore"] {
        let s = use_of(card, keyword);
        assert_eq!((activated(&s, P0), activated(&s, P1)), (1, 0), "{keyword}");
    }
}

/// Rule 603.2c: "whenever an opponent discards a card or mills one or more
/// cards": once for each card discarded, once for the cards milled together.
#[test]
fn an_ability_may_trigger_per_card_and_per_group() {
    let watcher = CardDefinition::enchantment(OracleId::new("watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::discards(Who::Opponent),
                Trigger::OneOrMore(EventFilter::milled(
                    Who::Opponent,
                    ObjectFilter::in_zone(FilterZone::Any),
                )),
            ]),
            vec![],
            Effect::gain_life(1),
        ));
    let opponent = PlayerRef::EachOpponent;
    for (effect, triggers) in [
        (
            Effect::Mill {
                player: opponent,
                count: Amount::Fixed(3),
            },
            1,
        ),
        (
            Effect::Discard {
                player: opponent,
                count: Some(Amount::Fixed(2)),
            },
            2,
        ),
    ] {
        let sorcery = CardDefinition::sorcery(OracleId::new("sorcery"), "Sorcery", "{0}")
            .spell(vec![], effect);
        let s = Scenario::new()
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, sorcery)
            .hand(P1, &[FOREST, FOREST])
            .unknown_library(P1, 5)
            .build();
        let card = s.find_in_hand_named(P0, "Sorcery").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(s.stack.len(), triggers);
    }
}

/// Rules 603.7c / 603.10a: "whenever one of those creatures dies this turn"
/// finds the permanent the card in the graveyard was, and not another.
#[test]
fn those_creatures_are_known_as_they_die() {
    let mark = CardDefinition::sorcery(OracleId::new("mark"), "Mark", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(1, DamageTo::Target(0)).named("damaged"),
            Effect::delayed(
                mtg_engine::state::DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                ))),
                Effect::gain_life(1),
            ),
        ]),
    );
    let kill = CardDefinition::sorcery(OracleId::new("kill"), "Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .card_in_hand(P0, mark)
        .card_in_hand(P0, kill)
        .build();
    let [angel, elves] = [SERRA_ANGEL, LLANOWAR_ELVES].map(|c| bf(&s, P1, &c));
    let play = |s: &GameState, name, at| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let cast = cast_from(s, P0, card, vec![Target::Object(at)], Payment::default());
        resolve_stack(&cast.unwrap())
    };
    let marked = play(&s, "Mark", angel);
    assert_eq!(play(&marked, "Kill", angel).player(P0).life, 21);
    assert_eq!(play(&marked, "Kill", elves).player(P0).life, 20);
}

/// Rules 700.1 / 400.7 / 120.1: "a source you controlled dealt 5 or more
/// damage this turn" adds up one source's damage, dealt at different times
/// and to different players and permanents, and never two sources' damage;
/// damage it dealt under another player's control isn't yours.
#[test]
fn the_most_damage_one_source_you_controlled_dealt() {
    let pinger = |id: &str, n: i32| {
        CardDefinition::artifact(OracleId::new(id), id, "{0}").with_ability(
            Ability::activated(vec![], vec![TargetSpec::any_target()], Effect::damage(n, 0))
                .with_text("{0}: This deals damage to any target."),
        )
    };
    let count = || {
        sorcery(
            "Greatest Source",
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::GreatestSumOfOne {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .with(EventPredicate::SourceControlledThen(Who::You)),
                    window: Window::ThisTurn,
                    role: EventRole::Source,
                },
            },
        )
    };
    let s = Scenario::new()
        .permanent(P0, pinger("Two", 2))
        .permanent(P0, pinger("Three", 3))
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, count())
        .card_in_hand(P0, count())
        .card_in_hand(P0, count())
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let [two, three] = ["Two", "Three"].map(|n| s.find_on_battlefield_named(P0, n).unwrap());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ping = |s: &GameState, p, source, at| {
        resolve_top(&activate(s, p, source, 0, vec![at], Payment::default()).unwrap())
    };
    let gained = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Greatest Source").unwrap();
        let before = s.player(P0).life;
        let s = resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap());
        (s.player(P0).life - before, s)
    };
    let (none, s) = gained(&s);
    assert_eq!(none, 0, "nothing dealt damage");
    // "Two" deals 2 to the player and 2 to the creature; "Three" 3.
    let s = ping(&s, P0, two, Target::Player(P1));
    let s = ping(&s, P0, two, Target::Object(bear));
    let s = ping(&s, P0, three, Target::Player(P1));
    let (most, s) = gained(&s);
    assert_eq!(most, 4, "one source's damage, added up");
    // Given away, its damage is the opponent's.
    let s = give_away(&s, P0, two);
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, two, 0, vec![Target::Player(P0)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let (most, _) = gained(&s);
    assert_eq!(most, 4);
}

/// Rules 120.1 / 700.1: "the greatest amount of damage dealt by a source to
/// a permanent or player this turn": one source's to one recipient, added up
/// over the turn; not what one source dealt several, nor several sources one.
#[test]
fn the_greatest_damage_one_source_dealt_one_recipient_this_turn() {
    let pinger = |id: &str| {
        CardDefinition::artifact(OracleId::new(id), id, "{0}").with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        ))
    };
    let s = Scenario::new()
        .permanent(P0, pinger("A"))
        .permanent(P0, pinger("B"))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(
            P0,
            sorcery(
                "Greatest",
                gain(Amount::GreatestDamageBySourceToRecipient {
                    window: Window::ThisTurn,
                }),
            ),
        )
        .build();
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let ping = |s: &GameState, source: &str, target| {
        let source = s.find_on_battlefield_named(P0, source).unwrap();
        resolve_top(&activate(s, P0, source, 0, vec![target], Payment::default()).unwrap())
    };
    let life = |s: &GameState| cast_and_resolve(s, P0, "Greatest").player(P0).life;
    assert_eq!(life(&s), 20, "none dealt");
    let s = ping(&ping(&s, "A", Target::Player(P1)), "A", bears);
    let s = ping(&s, "B", Target::Player(P1));
    assert_eq!(life(&s), 22);
    let s = ping(&s, "A", Target::Player(P1));
    assert_eq!(life(&s), 24, "A dealt P1 2 twice");
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    let greatest = s.evaluate_amount(
        &Amount::GreatestDamageBySourceToRecipient {
            window: Window::ThisTurn,
        },
        P0,
        None,
    );
    assert_eq!(greatest, 0, "a new turn");
}
