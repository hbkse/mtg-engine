//! Rules 614.1c / 614.12: an "as this enters" effect of a permanent that was
//! a spell knows how that spell was cast: whether it was kicked (702.33d),
//! the X chosen for it (107.3m) and whether it was cast at all.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// "Kicker {G}. As this creature enters, if it was kicked, you gain 3
/// life. As this creature enters, if it was cast, you gain 1 life."
fn kicked_enterer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-kicked-enterer"),
        "Kicked Enterer",
        "{1}{G}",
        &["Elf"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{G}"))
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::when(Condition::Kicked, Effect::gain_life(3))),
    }))
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::when(Condition::WasCast, Effect::gain_life(1))),
    }))
}

/// "As this creature enters, you gain X life."
fn x_enterer() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-x-enterer"),
        "X Enterer",
        "{X}{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::X,
        }),
    }))
}

fn cast_enterer(kicked: bool) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, kicked_enterer())
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.player(P0).hand[0];
    let additional = if kicked {
        vec![AdditionalCost::Kicker { times: 1 }]
    } else {
        vec![]
    };
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            additional,
            ..Payment::from_pool()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// Rules 702.33d / 614.12: "if it was kicked" holds for an as-enters
/// effect of the permanent a kicked spell became, and not otherwise.
#[test]
fn as_enters_effect_knows_the_spell_was_kicked() {
    assert_eq!(cast_enterer(true).player(P0).life, 24);
    assert_eq!(cast_enterer(false).player(P0).life, 21);
}

/// Rule 107.3m: the X of an as-enters replacement effect is the X chosen
/// for the spell the permanent was.
#[test]
fn as_enters_effect_uses_the_spells_x() {
    let s = Scenario::new()
        .card_in_hand(P0, x_enterer())
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = s.player(P0).hand[0];
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 614.12a / 614.1c: "as this enters, you may return a nonland
/// permanent you control to its owner's hand. If you do, it enters with a
/// +1/+1 counter": choosing one returns it and adds the counter; choosing
/// none does neither.
#[test]
fn as_this_enters_you_may_return_a_permanent_for_a_counter() {
    let sphinx = CardDefinition::creature(
        OracleId::new("test-rescuer"),
        "Test Rescuer",
        "{0}",
        &["Sphinx"],
        3,
        2,
    )
    .with_ability(Ability::as_enters_may_choose_object(
        ObjectFilter::permanent()
            .you_control()
            .not_type(CardType::Land),
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .card_in_hand(P0, sphinx)
        .build();
    let card = s.find_in_hand_named(P0, "Test Rescuer").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EnterChooseObject {
        candidates,
        optional: true,
        ..
    }) = &s.pending
    else {
        panic!("may return one: {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "the Bears, not the Forest");
    let bears = candidates[0];
    let returned = choose(&s, P0, vec![bears]);
    assert!(returned.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let me = returned
        .find_on_battlefield_named(P0, "Test Rescuer")
        .unwrap();
    assert_eq!(
        returned
            .object(me)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let me = declined
        .find_on_battlefield_named(P0, "Test Rescuer")
        .unwrap();
    assert_eq!(
        declined
            .object(me)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Rule 614.12a: "as this enters, choose an artifact you control" is made
/// as it enters, so not among artifacts entering at the same time
/// (Phylactery Lich's ruling): only the one already there is offered.
#[test]
fn as_this_enters_choose_ignores_permanents_entering_with_it() {
    let lich = CardDefinition::creature(
        OracleId::new("test-lich"),
        "Test Lich",
        "{0}",
        &["Zombie"],
        5,
        5,
    )
    .with_ability(Ability::as_enters_choose_object(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
        None,
    ));
    let relic = |id: &str| CardDefinition::artifact(OracleId::new(id), id, "{1}");
    let vaults = CardDefinition::sorcery(OracleId::new("test-vaults"), "Test Vaults", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature, CardType::Artifact]),
            ),
            owner_controls: true,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, relic("old-relic"))
        .card_in_graveyard(P0, relic("new-relic"))
        .card_in_graveyard(P0, lich)
        .card_in_graveyard(P0, relic("newer-relic"))
        .card_in_hand(P0, vaults)
        .build();
    let old = s.find_on_battlefield_named(P0, "old-relic").unwrap();
    let card = s.find_in_hand_named(P0, "Test Vaults").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EnterChooseObject { candidates, .. }) = &s.pending else {
        panic!("asks: {:?}", s.pending);
    };
    assert_eq!(candidates, &vec![old]);
}

/// Rules 614.1c / 614.12 / 110.2: "this permanent enters under the control
/// of an opponent of your choice": the opponent is chosen as it enters (one
/// opponent: no choice) and it enters under their control, so its "when
/// this enters" and "at the beginning of your upkeep" are theirs.
#[test]
fn rule_614_1c_enters_under_the_control_of_a_chosen_opponent() {
    let gift = CardDefinition::enchantment(OracleId::new("test-gift"), "Gift", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(
            StaticAbility::EntersUnderChosenPlayersControl,
        ))
        .with_ability(
            Ability::when_enters(Effect::gain_life(2)).with_text("When it enters, do it."),
        );
    let s = Scenario::new().card_in_hand(P0, gift).build();
    let card = s.find_in_hand_named(P0, "Gift").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let gift = s
        .find_on_battlefield_named(P1, "Gift")
        .expect("under P1's control");
    assert_eq!(s.object(gift).unwrap().owner, P0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1, "its trigger is P1's");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 22));
}

/// Rules 614.1c / 614.12 (Golgari Raiders' ruling): "enters with a +1/+1
/// counter for each creature card in your graveyard", put onto the
/// battlefield from your graveyard, counts itself: the number is
/// determined just before it enters, while it's still there.
#[test]
fn rule_614_1c_entering_from_the_graveyard_counts_itself() {
    let raiders = CardDefinition::creature(
        OracleId::new("test-raiders"),
        "Raiders",
        "{0}",
        &["Elf"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            ),
            what: Aggregate::Count,
        },
        condition: None,
    }));
    let raise = CardDefinition::instant(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let raised = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Raise").unwrap();
        let dead = s
            .player(P0)
            .graveyard
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Raiders")
            .unwrap();
        let s = resolve_top(
            &cast_from(s, P0, card, vec![Target::Object(dead)], Payment::default()).unwrap(),
        );
        let raiders = s.find_on_battlefield_named(P0, "Raiders").unwrap();
        s.object(raiders)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let s = Scenario::new()
        .card_in_graveyard(P0, raiders.clone())
        .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .card_in_hand(P0, raise.clone())
        .build();
    assert_eq!(raised(&s), 3);
    // Also one that died this turn: a 0/0 on the battlefield (704.5f).
    let s = Scenario::new()
        .permanent(P0, raiders)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, raise)
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    assert_eq!(raised(&s), 2);
}

/// Bolts the Stuffy Doll P0 controls: its trigger deals 3 damage to its
/// chosen player.
fn bolt_the_doll(s: &GameState) -> GameState {
    let doll = s.find_on_battlefield(P0, &STUFFY_DOLL).unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .add_to(s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(doll)],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

/// Rules 614.12a / 607.2d: a permanent a scenario places with "as this
/// enters, choose a player" has a chosen player: by default its
/// controller's opponent (as a battle's protector is, 310.9a), so Stuffy
/// Doll's damage reaches someone.
#[test]
fn rule_614_12a_a_placed_permanent_has_an_opponent_as_its_chosen_player() {
    let s = Scenario::new().battlefield(P0, &[STUFFY_DOLL]).build();
    let doll = s.find_on_battlefield(P0, &STUFFY_DOLL).unwrap();
    assert_eq!(s.object(doll).unwrap().chosen_player, Some(P1));
    let s = bolt_the_doll(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

/// Rules 614.12a / 607.2d: a scenario may choose the player itself
/// (`Scenario::chosen_player`, and `chosen_players` in a `ScenarioSpec`).
#[test]
fn rule_614_12a_a_scenario_chooses_a_placed_permanents_player() {
    let s = Scenario::new()
        .battlefield(P0, &[STUFFY_DOLL])
        .chosen_player(P0, &STUFFY_DOLL, P0)
        .build();
    let s = bolt_the_doll(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 20));
    let spec: mtg_engine::scenario::ScenarioSpec = serde_json::from_value(serde_json::json!({
        "zones": [{ "player": 0, "zone": "battlefield", "cards": [STUFFY_DOLL.to_string()] }],
        "chosen_players": [[0, STUFFY_DOLL.to_string(), 0]]
    }))
    .unwrap();
    let s = spec.to_scenario().unwrap().build();
    let doll = s.find_on_battlefield(P0, &STUFFY_DOLL).unwrap();
    assert_eq!(s.object(doll).unwrap().chosen_player, Some(P0));
}

/// Rules 707.10 / 702.33d / 608.3f: a copy of a kicked permanent spell is
/// kicked too, and the token it becomes knows it ("if it was kicked"),
/// though that copy wasn't cast.
#[test]
fn as_enters_effect_of_a_kicked_spells_copy_knows_it_was_kicked() {
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Test Twin", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P0, kicked_enterer())
        .card_in_hand(P0, twin)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Kicked Enterer").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let spell = spell_at(&s, 0);
    let twin = s.find_in_hand_named(P0, "Test Twin").unwrap();
    let mut s = cast_from(
        &s,
        P0,
        twin,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(_) => option(&s, P0, 0),
            None => resolve_top(&s),
        };
    }
    // The token: 3 (kicked); the card: 3 + 1 (cast).
    assert_eq!(s.player(P0).life, 27);
}

/// Rules 614.12a / 614.1c / 118.3: "As this creature enters, you may put
/// two cards your opponents own from exile into their owners' graveyards.
/// If you do, it enters with four +1/+1 counters": exactly two are
/// chosen; with only one such card, nothing is asked.
#[test]
fn as_this_enters_you_may_put_two_exiled_cards_into_graveyards() {
    let despoiler = || {
        CardDefinition::creature(
            OracleId::new("test-despoiler"),
            "Test Despoiler",
            "{0}",
            &["Eldrazi"],
            5,
            5,
        )
        .with_ability(Ability::as_enters_may_choose_objects(
            ObjectFilter::card_in_exile().owned_by(ControllerFilter::Opponent),
            2,
            Effect::seq(vec![
                Effect::PutIntoGraveyard(Objects::named("chosen")),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(4),
                },
            ]),
        ))
    };
    let s = Scenario::new()
        .card_in_hand(P0, despoiler())
        .exile(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .exile(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Despoiler").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EnterChooseObject {
        candidates,
        count: 2,
        ..
    }) = &s.pending
    else {
        panic!("may choose two: {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "not the card it owns");
    let (a, b) = (candidates[0], candidates[1]);
    let one = GameAction::ChooseObjects {
        player: P0,
        objects: vec![a],
    };
    assert!(apply(&s, one, &ApplyFlags::NONE).is_err(), "exactly two");
    let done = choose(&s, P0, vec![a, b]);
    assert!(done.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(done.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let me = done
        .find_on_battlefield_named(P0, "Test Despoiler")
        .unwrap();
    assert_eq!(
        done.object(me)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    let declined = choose(&s, P0, vec![]);
    let me = declined
        .find_on_battlefield_named(P0, "Test Despoiler")
        .unwrap();
    assert_eq!(
        declined
            .object(me)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    // With only one, nothing is asked.
    let s = Scenario::new()
        .card_in_hand(P0, despoiler())
        .exile(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Despoiler").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Rules 614.12a / 614.1c / 107.1c: "As this enters, you may reveal any
/// number of other artifact cards from your hand. It enters with a +1/+1
/// counter on it for each card revealed this way" (Arsenal Thresher): any
/// number of them, none included; the revealed cards stay in hand.
#[test]
fn as_this_enters_you_may_reveal_any_number_of_cards() {
    let thresher = CardDefinition::creature(
        OracleId::new("test-thresher"),
        "Test Thresher",
        "{0}",
        &["Construct"],
        2,
        2,
    )
    .with_ability(Ability::as_enters_may_choose_any_number(
        ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Artifact),
        Effect::seq(vec![
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Aggregate {
                    over: Objects::named("revealed"),
                    what: Aggregate::Count,
                },
            },
        ]),
    ));
    let s = Scenario::new()
        .card_in_hand(P0, thresher)
        .hand(P0, &[ORNITHOPTER, SOL_RING, GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Thresher").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EnterChooseObject {
        candidates,
        any_number: true,
        ..
    }) = &s.pending
    else {
        panic!("any number: {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the two artifact cards");
    assert_prompt_readable("reveal any number", &s);
    let counters = |s: &GameState| {
        let me = s.find_on_battlefield_named(P0, "Test Thresher").unwrap();
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    let (a, b) = (candidates[0], candidates[1]);
    let both = choose(&s, P0, vec![a, b]);
    assert_eq!(counters(&both), 2);
    assert_eq!(both.player(P0).hand.len(), 3, "revealed cards stay in hand");
    assert_eq!(counters(&choose(&s, P0, vec![a])), 1);
    assert_eq!(counters(&choose(&s, P0, vec![])), 0);
    let twice = GameAction::ChooseObjects {
        player: P0,
        objects: vec![a, a],
    };
    assert!(
        apply(&s, twice, &ApplyFlags::NONE).is_err(),
        "different cards"
    );
}

/// Rules 607.2d / 614.12a: "choose white Citizen, ..., or green Saproling
/// ... create a token of the chosen color and type" (Sarpadian Empires,
/// Vol. VII): a linked ability asks which option was chosen.
#[test]
fn rule_607_2d_an_ability_reads_which_type_was_chosen() {
    let zero = || Cost::Mana(ManaCost::parse("{0}").unwrap());
    let gain = |n: i32| Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(n),
    };
    let book = CardDefinition::artifact(OracleId::new("test-book"), "Test Book", "{0}")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::CreatureType,
            &["Goblin", "Elf"],
        ))
        .with_ability(
            Ability::activated(
                vec![zero()],
                vec![],
                Effect::seq(vec![
                    Effect::when(Condition::ChosenTypeIs("Goblin".into()), gain(1)),
                    Effect::when(Condition::ChosenTypeIs("Elf".into()), gain(2)),
                ]),
            )
            .with_text("{0}: You gain 1 life if Goblin was chosen, 2 if Elf was."),
        );
    let s = Scenario::new().card_in_hand(P0, book).build();
    let card = s.find_in_hand_named(P0, "Test Book").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Elf");
    let book = s.find_on_battlefield_named(P0, "Test Book").unwrap();
    let index = ability_index(&s, book, "{0}: You gain");
    let s = resolve_top(&activate(&s, P0, book, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 705.1-705.2 / 208.2b: "as this creature enters, flip a coin. If
/// the coin comes up heads, it enters as a 5/2 creature with haste; tails,
/// a 2/5 creature with defender" (Molten Sentry): the coin decides, no
/// player is asked; with coins coming up heads (705.3) it's the 5/2.
#[test]
fn rule_705_2_a_coin_flipped_as_it_enters_decides_what_it_becomes() {
    let enters_as = |p: i32, t: i32, keyword: Keyword| CharacteristicChanges {
        set_base_pt: Some((p, t)),
        add_abilities: vec![Ability::Keyword(keyword)],
        ..Default::default()
    };
    let sentry = CardDefinition::creature(
        OracleId::new("test-sentry"),
        "Test Sentry",
        "{0}",
        &[],
        0,
        0,
    )
    .with_ability(Ability::as_enters_flip_coin_becomes(
        enters_as(5, 2, Keyword::Haste),
        enters_as(2, 5, Keyword::Defender),
    ));
    let heads = CardDefinition::artifact(OracleId::new("test-heads"), "Test Heads", "{0}")
        .with_ability(Ability::Static(StaticAbility::CoinsComeUpHeads {
            who: Who::You,
        }));
    let enter = |with_heads: bool| {
        let mut sc = Scenario::new().card_in_hand(P0, sentry.clone());
        if with_heads {
            sc = sc.permanent(P0, heads.clone());
        }
        let s = sc.build();
        let card = s.find_in_hand_named(P0, "Test Sentry").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert!(s.pending.is_none(), "no choice: {:?}", s.pending);
        let id = s.find_on_battlefield_named(P0, "Test Sentry").unwrap();
        (s.power(id), s.toughness(id))
    };
    assert_eq!(enter(true), (Some(5), Some(2)));
    assert!(matches!(
        enter(false),
        (Some(5), Some(2)) | (Some(2), Some(5))
    ));
}

/// Rule 614.12: "as this enters, you may reveal any number of [cards] from
/// your hand" is applied before it and what enters with it are on the
/// battlefield, so a card entering from that hand at the same time is still
/// there to be chosen (Arsenal Thresher's ruling); one already on the
/// battlefield isn't.
#[test]
fn rule_614_12_a_card_entering_from_hand_with_it_may_be_chosen() {
    let thresher = CardDefinition::creature(
        OracleId::new("test-thresher"),
        "Thresher",
        "{0}",
        &["Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_enters_may_choose_any_number(
        ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Artifact),
        Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Aggregate {
                over: Objects::named("chosen"),
                what: Aggregate::Count,
            },
        },
    ));
    let gizmo = CardDefinition::artifact(OracleId::new("test-gizmo"), "Gizmo", "{0}");
    let drop_all = CardDefinition::sorcery(OracleId::new("test-drop-all"), "Drop All", "{0}")
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Artifact),
            )),
        );
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .card_in_hand(P0, thresher)
        .card_in_hand(P0, gizmo)
        .card_in_hand(P0, drop_all)
        .build();
    let card = s.find_in_hand_named(P0, "Drop All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let Some(Decision::EnterChooseObject { candidates, .. }) = s.pending.clone() else {
        panic!("expected the Thresher's choice, got {:?}", s.pending);
    };
    let gizmo = s.find_on_battlefield_named(P0, "Gizmo").unwrap();
    assert_eq!(candidates, vec![gizmo]);
    let s = choose(&s, P0, vec![gizmo]);
    let me = s.find_on_battlefield_named(P0, "Thresher").unwrap();
    assert_eq!(s.power(me), Some(3));
}

/// Rule 614.13: "as this enters, sacrifice all lands you control": the
/// lands leave as it enters, before anything can use an ability it gives
/// them; a permanent already there sees each one sacrificed.
#[test]
fn rule_614_13_as_this_enters_sacrifice_lands() {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    let terrain = CardDefinition::enchantment(OracleId::new("test-terrain"), "Terrain", "{0}")
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::sacrifice(Objects::Matching(lands()))),
        }));
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Sacrificed).object(lands())),
            vec![],
            Effect::gain_life(10),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .permanent(P0, watcher)
        .card_in_hand(P0, terrain)
        .build();
    let card = s.find_in_hand_named(P0, "Terrain").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Terrain").is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 40);
}

/// Rules 614.12 / 614.12a: "as this enters, sacrifice all lands you
/// control" happens before it and what enters with it are on the
/// battlefield: a land entering at the same time stays, whichever is put
/// down first, and whether or not a choice holds back the entry; "whenever a
/// land you control is put into a graveyard" of a permanent entering with it
/// (or its own) doesn't trigger.
#[test]
fn rule_614_12_as_enters_actions_leave_permanents_entering_with_it() {
    let razer = |chooses: bool| {
        let c =
            CardDefinition::creature(OracleId::new("test-razer"), "Razer", "{0}", &["Rat"], 1, 1)
                .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
                    effect: Box::new(Effect::sacrifice(Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ))),
                }));
        if chooses {
            c.with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        } else {
            c
        }
    };
    let mourn = |c: CardDefinition| {
        c.with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().with_type(CardType::Land)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a land is put into a graveyard, you gain 1 life."),
        )
    };
    let watcher = || {
        mourn(CardDefinition::creature(
            OracleId::new("test-land-mourner"),
            "Land Mourner",
            "{0}",
            &["Rat"],
            1,
            1,
        ))
    };
    let raise = CardDefinition::sorcery(OracleId::new("test-raise-all"), "Raise All", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Creature, CardType::Land]),
        )),
    );
    for chooses in [false, true] {
        for land_first in [false, true] {
            let mut sc = Scenario::new()
                .battlefield(P0, &[MOUNTAIN])
                .card_in_hand(P0, raise.clone());
            if land_first {
                sc = sc.graveyard(P0, &[FOREST]).card_in_graveyard(P0, watcher());
            }
            sc = sc.card_in_graveyard(P0, mourn(razer(chooses)));
            if !land_first {
                sc = sc.graveyard(P0, &[FOREST]).card_in_graveyard(P0, watcher());
            }
            let s = sc.build();
            let mut s = resolve_top(
                &cast_from(
                    &s,
                    P0,
                    s.find_in_hand_named(P0, "Raise All").unwrap(),
                    vec![],
                    Payment::default(),
                )
                .unwrap(),
            );
            if chooses {
                s = option(&s, P0, 0);
            }
            let case = format!("chooses {chooses}, land first {land_first}");
            assert!(s.pending.is_none(), "{case}: {:?}", s.pending);
            assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some(), "{case}");
            assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "{case}");
            assert_eq!(s.battlefield.len(), 3, "{case}");
            assert!(s.stack.is_empty(), "{case}");
        }
    }
}

/// Rule 614.12: a permanent whose entry waits for a choice still doesn't get
/// an "enters with a counter" effect of a permanent entering with it.
#[test]
fn rule_614_12_a_waiting_entry_ignores_modifiers_entering_with_it() {
    let horn = CardDefinition::creature(OracleId::new("test-horn"), "Horn", "{0}", &["Rat"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control().other(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }));
    let chooser = CardDefinition::creature(
        OracleId::new("test-chooser"),
        "Chooser",
        "{0}",
        &["Rat"],
        1,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color));
    let raise = CardDefinition::sorcery(OracleId::new("test-raise-all"), "Raise All", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P0, raise)
        .card_in_graveyard(P0, horn)
        .card_in_graveyard(P0, chooser)
        .build();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            s.find_in_hand_named(P0, "Raise All").unwrap(),
            vec![],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 0);
    let chooser = s.find_on_battlefield_named(P0, "Chooser").unwrap();
    assert_eq!(s.power(chooser), Some(1));
}

/// Rules 614.1c / 614.13: "as this enters, sacrifice any number of
/// creatures", without devour: with counters for each, or its power and
/// toughness becoming their total as they last existed, which a copy of it
/// copies (613.2a, 707.2) and the card doesn't keep (400.7).
#[test]
fn as_it_enters_sacrifice_any_number() {
    let eater = |becomes_their_total: bool| {
        CardDefinition::creature(OracleId::new("eater"), "eater", "{0}", &["Ooze"], 0, 0)
            .with_ability(Ability::Static(StaticAbility::AsEntersSacrifice {
                filter: ObjectFilter::creature(),
                counters_each: u32::from(!becomes_their_total),
                becomes_their_total,
            }))
    };
    let start = |total| {
        let s = Scenario::new()
            .card_in_hand(P0, eater(total))
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
            .battlefield(P1, &[BEAR_CUB])
            .build();
        let id = OracleId::new("eater");
        resolve_top(&cast(&s, P0, &id, vec![], Payment::default()))
    };
    let candidates = |s: &GameState| match &s.pending {
        Some(Decision::EnterSacrificing { candidates, .. }) => candidates.clone(),
        other => panic!("expected the sacrifice, got {other:?}"),
    };
    let find = |s: &GameState| s.find_on_battlefield(P0, &OracleId::new("eater"));
    let s = start(false);
    let s = choose(&s, P0, candidates(&s));
    let id = find(&s).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    // The Bear Cub is 2/2, the Savannah Lions 2/1.
    let s = start(true);
    let s = choose(&s, P0, candidates(&s));
    let id = find(&s).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(3)));
    assert_eq!(s.object(id).unwrap().copiable_values().power, Some(4));
    // Sacrificing nothing, it's 0/0 and dies.
    let s = start(true);
    let s = choose(&s, P0, vec![]);
    assert!(find(&s).is_none());
    let card = s.find_in_graveyard(P0, &OracleId::new("eater")).unwrap();
    assert_eq!(s.object(card).unwrap().card.power, Some(0));
}

/// Rule 400.7: "as this enters, it becomes your choice of ...": the choice
/// ends with the permanent: its card is the printed one again, ability and
/// all.
#[test]
fn a_choice_of_what_it_becomes_ends_as_it_leaves() {
    let id = OracleId::new("clay");
    let clay = CardDefinition::creature(id.clone(), "clay", "{0}", &["Shapeshifter"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::AsEntersBecomes {
            options: vec![CharacteristicChanges {
                set_base_pt: Some((3, 3)),
                ..CharacteristicChanges::default()
            }],
            by_coin_flip: false,
        }));
    let bounce = CardDefinition::sorcery(OracleId::new("bounce"), "bounce", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, clay.clone())
        .card_in_hand(P0, bounce)
        .build();
    let s = resolve_top(&cast(&s, P0, &id, vec![], Payment::default()));
    let s = option(&s, P0, 0);
    let there = s.find_on_battlefield(P0, &id).unwrap();
    assert_eq!(s.power(there), Some(3));
    let spell = s.find_in_hand_named(P0, "bounce").unwrap();
    let targets = vec![Target::Object(there)];
    let s = resolve_top(&cast_from(&s, P0, spell, targets, Payment::default()).unwrap());
    let card = s.find_in_hand(P0, &id).unwrap();
    assert_eq!(*s.object(card).unwrap().card, clay);
}

/// Rules 208.2b / 707.2: what it became is copied, and so is the ability:
/// a creature entering as a copy of a Primal Plasma makes the choice anew
/// (its later values over the copied ones, the abilities of both), and one
/// that becomes a copy has what was chosen.
#[test]
fn a_copy_that_enters_chooses_what_it_becomes_again() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[RUNECLAW_BEAR])
        .hand(P0, &[PRIMAL_PLASMA, CLONE, CYTOSHAPE])
        .build();
    let bear = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
    let s = resolve_top(&cast(&s, P0, &PRIMAL_PLASMA, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let plasma = s.find_on_battlefield(P0, &PRIMAL_PLASMA).unwrap();
    assert_eq!((s.power(plasma), s.toughness(plasma)), (Some(2), Some(2)));
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<GameState>(&json).unwrap(), s);

    let t = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let t = choose(&t, P0, vec![plasma]);
    assert!(matches!(t.pending, Some(Decision::EnterChoice { .. })));
    let t = option(&t, P0, 2);
    let copy = *t.battlefield.last().unwrap();
    assert_eq!((t.power(copy), t.toughness(copy)), (Some(1), Some(6)));
    assert!(t.has_keyword(copy, Keyword::Flying) && t.has_keyword(copy, Keyword::Defender));

    let target = vec![Target::Object(bear)];
    let t = resolve_top(&cast(&s, P0, &CYTOSHAPE, target, Payment::from_pool()));
    let t = choose(&t, P0, vec![plasma]);
    assert!(t.pending.is_none());
    assert_eq!((t.power(bear), t.toughness(bear)), (Some(2), Some(2)));
    assert!(t.has_keyword(bear, Keyword::Flying));
}

/// "[Filter] lose all abilities."
fn silence(name: &str, what: CardType) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(name), name, "{0}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(what),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..CharacteristicChanges::default()
            },
        },
    ))
}

/// Rule 614.12: how a permanent enters is judged by its characteristics as
/// it would exist on the battlefield: one that would have lost its "as this
/// enters" ability there (a nonbasic land under Blood Moon, a creature under
/// Humility) does nothing and is asked nothing.
#[test]
fn rule_614_12_an_as_enters_ability_it_would_have_lost_does_nothing() {
    let abilities = [
        Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ))),
        }),
        Ability::as_enters_choose(EnterChoiceKind::PayLifeOrEnterTapped(2)),
        Ability::as_enters_choose(EnterChoiceKind::Color),
        Ability::as_enters_exile(ObjectFilter::card_in_graveyard()),
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent(),
            except: CopyExceptions::default(),
            then: None,
        }),
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter: ObjectFilter::permanent(),
            then: None,
            optional: false,
            count: 1,
            any_number: false,
        }),
    ];
    let id = OracleId::new("test-place");
    for ability in abilities {
        for silenced in [false, true] {
            let place = CardDefinition::land(id.clone(), "Place").with_ability(ability.clone());
            let mut sc = Scenario::new()
                .card_in_hand(P0, place)
                .graveyard(P0, &[BEAR_CUB])
                .permanent(
                    P0,
                    CardDefinition::artifact(OracleId::new("test-bauble"), "Bauble", "{0}"),
                );
            if silenced {
                sc = sc.permanent(P1, silence("Hush", CardType::Land));
            }
            let s = play_land(&sc.build(), P0, &id);
            let bauble = s.find_on_battlefield_named(P0, "Bauble").is_some();
            let did = s.pending.is_some() || !bauble;
            assert_eq!(did, !silenced, "{ability:?}");
            if silenced {
                let place = s.find_on_battlefield(P0, &id).unwrap();
                assert!(!s.object(place).unwrap().tapped);
            }
        }
    }
}

/// Rule 614.12: only effects that already exist are taken into account: what
/// takes the ability away but enters at the same time doesn't stop it.
#[test]
fn rule_614_12_an_effect_entering_with_it_doesnt_take_its_as_enters_ability() {
    let raise = CardDefinition::sorcery(OracleId::new("test-raise-all"), "Raise All", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard().you_own(),
        )),
    );
    let abilities: Vec<Vec<Ability>> = vec![
        vec![Ability::as_enters_choose(EnterChoiceKind::Color)],
        vec![Ability::devour(1)],
        vec![Ability::amplify(1)],
        vec![Ability::Static(StaticAbility::Riot)],
        vec![Ability::Static(StaticAbility::Unleash)],
        vec![Ability::enters_only_if_you_may_discard(
            ObjectFilter::card_in_hand(),
        )],
        vec![Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::creature().you_control(),
            ))),
        })],
    ];
    for abilities in abilities {
        for silence_first in [false, true] {
            let beast = abilities.iter().cloned().fold(
                CardDefinition::creature(OracleId::new("beast"), "Beast", "{0}", &["Bear"], 3, 3),
                |c, a| c.with_ability(a),
            );
            let mut sc = Scenario::new()
                .card_in_hand(P0, raise.clone())
                .hand(P0, &[BEAR_CUB])
                .battlefield(P0, &[BEAR_CUB]);
            if silence_first {
                sc = sc.card_in_graveyard(P0, silence("Hush", CardType::Creature));
            }
            sc = sc.card_in_graveyard(P0, beast);
            if !silence_first {
                sc = sc.card_in_graveyard(P0, silence("Hush", CardType::Creature));
            }
            let s = sc.build();
            let card = s.find_in_hand_named(P0, "Raise All").unwrap();
            let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
            let case = format!("{abilities:?}, silence first: {silence_first}");
            let candidates = match &s.pending {
                Some(
                    Decision::EnterSacrificing { candidates, .. }
                    | Decision::EnterRevealing { candidates, .. },
                ) => candidates.clone(),
                Some(_) => continue,
                None => {
                    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "{case}");
                    continue;
                }
            };
            // The counters it was told to enter with, it enters with.
            let s = choose(&s, P0, candidates);
            let beast = s.find_on_battlefield_named(P0, "Beast").unwrap();
            assert_eq!(s.power(beast), Some(4), "{case}");
        }
    }
}

/// Rule 614.12: what changes how a permanent enters is what there is just
/// before it's on the battlefield, whether it was cast or played, is put
/// there or is a token: no number or condition counts it, its own effects
/// change nothing else yet (Arwen's ruling: her toughness as the creature is
/// entering), and what it's about to end still applies to it.
#[test]
fn rule_614_12_a_permanent_isnt_there_yet_as_it_enters() {
    fn creature(name: &str, toughness: i32) -> CardDefinition {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &["Beast"], 1, toughness)
    }
    let how_many = |what: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(what),
        what: Aggregate::Count,
    };
    let with_counters = |filter: ObjectFilter, count: Amount| StaticAbility::EntersWithCounters {
        filter,
        counter: CounterKind::PlusOnePlusOne,
        count,
        condition: None,
    };
    let yours = || ObjectFilter::creature().you_control();
    let toughness = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Toughness,
    };
    // What there is already, what enters, and its counters.
    let elf = creature("Elf", 1).with_ability(Ability::Static(with_counters(
        yours().other(),
        toughness.clone(),
    )));
    let lord = creature("Lord", 4).with_ability(Ability::anthem(yours().other(), 1, 1));
    let horde = creature("Horde", 1).with_ability(Ability::Static(with_counters(
        ObjectFilter::attached_self(),
        how_many(yours()),
    )));
    let cards = ObjectFilter::card_in_graveyard()
        .you_control()
        .with_type(CardType::Creature);
    let either = ObjectFilter::in_zone(FilterZone::Any).any_of(vec![yours(), cards]);
    let drake = creature("Drake", 1).with_ability(Ability::Static(with_counters(
        ObjectFilter::attached_self(),
        how_many(either),
    )));
    let camp = |least: i32| {
        CardDefinition::enchantment(OracleId::new("camp"), "Camp", "{0}").with_ability(
            Ability::as_long_as(
                Condition::AmountAtLeast {
                    amount: how_many(yours()),
                    n: least,
                },
                with_counters(yours(), Amount::Fixed(1)),
            ),
        )
    };
    let next = CardDefinition::enchantment(OracleId::new("next"), "Next", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters { what: yours() },
            instead: Instead::EntersWithCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: how_many(yours()),
            },
        }),
    );
    let hush =
        creature("Hush", 1).with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        }));
    let blob =
        creature("Blob", 1).with_ability(Ability::Static(StaticAbility::EntersWithCounterChoice {
            options: vec![CounterKind::PlusOnePlusOne],
            count: how_many(yours()),
            repeats: true,
        }));
    let put = |name: &str, effect: Effect, targets: Vec<TargetSpec>| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(targets, effect)
    };
    for (there, new, counters) in [
        (&elf, &lord, 1),
        (&elf, &horde, 2),
        (&elf, &drake, 2),
        (&camp(2), &creature("Ox", 1), 0),
        (&camp(1), &creature("Ox", 1), 1),
        (&next, &creature("Ox", 1), 1),
        (&next, &blob, 2),
        (&elf, &hush, 1),
    ] {
        for how in ["cast", "put", "made"] {
            let case = format!("{} {how} with {}", new.name, there.name);
            // There's a creature already in each.
            let s = Scenario::new().permanent(P0, there.clone());
            let s = match there.has_type(CardType::Creature) {
                true => s,
                false => s.permanent(P0, creature("Bear", 2)),
            };
            let (s, spell) = match how {
                "cast" => (s.card_in_hand(P0, new.clone()), &*new.name),
                "put" => {
                    let card = ObjectFilter::card_in_graveyard();
                    let raise = Effect::put_onto_battlefield(Objects::Target(0));
                    let raise = put("Raise", raise, vec![TargetSpec::object(card)]);
                    let s = s.card_in_graveyard(P0, new.clone());
                    (s.card_in_hand(P0, raise), "Raise")
                }
                _ => {
                    let make = Effect::create_tokens(new.clone(), 1);
                    (s.card_in_hand(P0, put("Make", make, vec![])), "Make")
                }
            };
            let s = s.build();
            let targets = s.player(P0).graveyard.iter().map(|id| Target::Object(*id));
            let targets = targets.collect();
            let card = s.find_in_hand_named(P0, spell).unwrap();
            let mut s = resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap());
            while s.pending.is_some() {
                s = option(&s, P0, 0);
            }
            let it = s.permanents().find(|o| o.card.name == new.name);
            let it = it.unwrap_or_else(|| panic!("{case}"));
            // Its card was still in the graveyard.
            let counters = counters + u32::from(new.name == "Drake" && how == "put");
            assert_eq!(it.counter(&CounterKind::PlusOnePlusOne), counters, "{case}");
        }
    }
    // "This land enters tapped unless you control a Swamp", where each land
    // is one: it doesn't see itself.
    let tomb = CardDefinition::enchantment(OracleId::new("tomb"), "Tomb", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Swamp".into()],
                ..Default::default()
            },
        }),
    );
    let swamp = ObjectFilter::permanent().subtype("Swamp").you_control();
    let summit =
        CardDefinition::land(OracleId::new("summit"), "Summit").with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: how_many(swamp),
                n: 1,
            })),
            StaticAbility::EntersTapped {
                filter: ObjectFilter::attached_self(),
            },
        ));
    for other in [false, true] {
        let s = Scenario::new()
            .permanent(P1, tomb.clone())
            .card_in_hand(P0, summit.clone());
        let s = if other {
            s.battlefield(P0, &[FOREST])
        } else {
            s
        };
        let s = play_land(&s.build(), P0, &OracleId::new("summit"));
        let summit = s.find_on_battlefield_named(P0, "Summit").unwrap();
        assert!(s.characteristics(summit).unwrap().has_subtype("Swamp"));
        assert_eq!(s.object(summit).unwrap().tapped, !other);
    }
}

/// Rules 608.2c / 614.12a: a permanent an instruction puts onto the
/// battlefield has entered, its choices made, before the next instruction
/// looks at it.
#[test]
fn rule_608_2c_an_entering_choice_comes_before_the_next_instruction() {
    let shifter = CardDefinition::creature(
        OracleId::new("test-shifter"),
        "Shifter",
        "{0}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        then: None,
        except: CopyExceptions::default(),
    }));
    let raise = CardDefinition::sorcery(OracleId::new("test-raise"), "Raise", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature),
            ))
            .named("entered"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("entered"),
                    what: Quantity::Power,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, shifter)
        .card_in_hand(P0, raise)
        .build();
    let card = s.find_in_hand_named(P0, "Raise").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// "Return all creature cards from your graveyard to the battlefield."
fn raise_all() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-raise-all"), "Raise All", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        )),
    )
}

/// "As this creature enters, choose a creature type. Whenever another
/// creature you control of the chosen type enters, you gain 1 life."
fn herald() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-herald"),
        "Herald",
        "{0}",
        &["Octopus"],
        1,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::triggered(
        Trigger::enters(ObjectFilter::creature().you_control().other().chosen_type()),
        vec![],
        Effect::gain_life(1),
    ))
}

/// Rules 603.6a / 614.12a: a permanent whose type is chosen as it enters sees
/// what enters at the same time, by the type chosen: "whenever another
/// creature you control of the chosen type enters", whichever is put down
/// first.
#[test]
fn rule_603_6a_a_type_chosen_as_it_enters_sees_what_enters_with_it() {
    for herald_first in [true, false] {
        let s = Scenario::new().card_in_hand(P0, raise_all());
        let s = if herald_first {
            s.card_in_graveyard(P0, herald()).graveyard(P0, &[BEAR_CUB])
        } else {
            s.graveyard(P0, &[BEAR_CUB]).card_in_graveyard(P0, herald())
        };
        let s = s.build();
        let raise = s.find_in_hand_named(P0, "Raise All").unwrap();
        let s = resolve_top(&cast_from(&s, P0, raise, vec![], Payment::default()).unwrap());
        for (chosen, triggers) in [("Bear", 1), ("Octopus", 0), ("Elf", 0)] {
            let s = name(&s, P0, chosen);
            assert_eq!(s.stack.len(), triggers, "{herald_first} {chosen}");
        }
    }
}

/// Rules 603.6a / 707.2: what enters as a copy has the copied abilities as it
/// enters, so its "whenever another creature enters" sees what enters at the
/// same time.
#[test]
fn rule_603_6a_a_copy_sees_what_enters_with_it() {
    let warden = CardDefinition::creature(
        OracleId::new("test-warden"),
        "Warden",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::enters(ObjectFilter::creature().other()),
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .card_in_hand(P0, raise_all())
        .graveyard(P0, &[CLONE, BEAR_CUB])
        .permanent(P1, warden)
        .build();
    let raise = s.find_in_hand_named(P0, "Raise All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, raise, vec![], Payment::default()).unwrap());
    let original = s.find_on_battlefield_named(P1, "Warden").unwrap();
    let s = choose(&s, P0, vec![original]);
    // The original's for the copy and the Bear, and the copy's for the Bear.
    let of = |p| s.stack.iter().filter(|e| e.controller == p).count();
    assert_eq!((of(P0), of(P1)), (1, 2));
}

/// Rules 603.2c / 603.6a: a choice made for one of them as they enter doesn't
/// make several creatures entering at the same time several events: "whenever
/// one or more creatures enter" triggers once.
#[test]
fn rule_603_2c_a_choice_as_it_enters_doesnt_part_what_enters_together() {
    let crowd = CardDefinition::enchantment(OracleId::new("test-crowd"), "Crowd", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Entered).object(ObjectFilter::creature()),
            ),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .card_in_hand(P0, raise_all())
        .card_in_graveyard(P0, herald())
        .graveyard(P0, &[BEAR_CUB])
        .permanent(P0, crowd)
        .build();
    let raise = s.find_in_hand_named(P0, "Raise All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, raise, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 0, "nothing has entered yet");
    let s = name(&s, P0, "Elf");
    assert_eq!(s.stack.len(), 1);
}

/// Rule 614.12a: "as this creature enters, an opponent chooses a creature
/// type": the opponent makes the choice, and "the chosen type" is it.
#[test]
fn an_opponent_chooses_the_type_as_it_enters() {
    let oppressor = CardDefinition::creature(
        OracleId::new("test-oppressor"),
        "Test Oppressor",
        "{0}",
        &["Octopus"],
        1,
        2,
    )
    .with_ability(Ability::as_enters_opponent_chooses(
        EnterChoiceKind::CreatureType,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().chosen_type(),
        1,
        1,
    ));
    let s = Scenario::new()
        .card_in_hand(P0, oppressor)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-oppressor"),
        vec![],
        Payment::default(),
    ));
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let s = name(&s, P1, "Bear");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3));
}

/// Rules 614.1c / 119.4: "as this creature enters, pay any amount of life.
/// The amount you pay can't be more than [N]", and what counts it later.
#[test]
fn life_paid_as_a_permanent_enters_has_a_limit() {
    let nameless =
        CardDefinition::creature(OracleId::new("test-nameless"), "Nameless", "{0}", &[], 0, 0)
            .star_pt(true, true)
            .with_ability(Ability::Static(StaticAbility::AsEntersPayLife {
                max: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                    what: Aggregate::Count,
                },
            }))
            .with_ability(Ability::Static(
                StaticAbility::CharacteristicPowerToughness {
                    power: Amount::LifePaidAsEntered,
                    toughness: Amount::LifePaidAsEntered,
                },
            ));
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .card_in_hand(P0, nameless)
        .build();
    let card = s.find_in_hand_named(P0, "Nameless").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_prompt_readable("pay life as it enters", &s);
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::PayLifeUpTo { max: 2 },
            ..
        })
    ));
    let answer = |n| {
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: n,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(answer(3).is_err());
    let s = answer(2).unwrap();
    let it = s.find_on_battlefield_named(P0, "Nameless").unwrap();
    assert_eq!((s.power(it), s.toughness(it)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).life, 18);
}

/// Rule 614.1a: "if an opponent would put a land onto the battlefield, that
/// player instead puts it onto the battlefield then sacrifices a land of
/// their choice": not a triggered ability, and the new land may go.
#[test]
fn something_can_follow_a_permanent_entering_as_part_of_the_same_event() {
    let equilibrium = CardDefinition::enchantment(OracleId::new("test-eq"), "Equilibrium", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .put_onto_battlefield_by(ControllerFilter::Opponent),
            },
            instead: Instead::EventThenEffect(Box::new(Effect::PlayerSacrifices {
                player: PlayerRef::ThatPlayer,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            })),
        }));
    let position = |player| {
        Scenario::new()
            .permanent(player, equilibrium.clone())
            .battlefield(P0, &[PLAINS])
            .hand(P0, &[FOREST])
            .build()
    };
    let s = play_land(&position(P1), P0, &FOREST);
    assert!(s.stack.is_empty());
    assert_prompt_readable("sacrifice after it enters", &s);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    // Its controller's own lands stay.
    let s = play_land(&position(P0), P0, &FOREST);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Rules 614.1a / 701.20a: "if this would die, return it to its owner's hand
/// instead. Until that player's next turn, that player plays with that card
/// revealed in their hand and can't play it".
#[test]
fn a_card_returned_instead_of_dying_can_stay_revealed_and_unplayable() {
    let that_card =
        || ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering));
    let owner = || PlayerRef::OwnerOf(mtg_engine::effect::That::Triggering);
    let phoenix = CardDefinition::creature(
        OracleId::new("test-phoenix"),
        "Phoenix",
        "{0}",
        &["Phoenix"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Then(
            Box::new(Instead::ReturnToHand),
            Box::new(Effect::UntilNextTurnOf {
                player: owner(),
                effect: Box::new(Effect::grant_player_abilities_to(
                    owner(),
                    vec![
                        Ability::Static(StaticAbility::PlayWithCardsRevealed(that_card())),
                        Ability::Static(StaticAbility::CantCast {
                            spells: that_card(),
                            casters: Who::You,
                        }),
                    ],
                )),
            }),
        ),
    }));
    let s = Scenario::new()
        .permanent(P0, phoenix.clone())
        .card_in_hand(P0, phoenix)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let other = s.find_in_hand_named(P0, "Phoenix").unwrap();
    let it = s.find_on_battlefield_named(P0, "Phoenix").unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(it)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let returned = *s
        .player(P0)
        .hand
        .iter()
        .find(|c| **c != other && face_name(&s, **c) == "Phoenix")
        .expect("returned to hand");
    assert!(s.visible_to(returned, P1));
    assert!(!s.visible_to(other, P1));
    let castable = |s: &GameState, c| cast_from(s, P0, c, vec![], Payment::from_pool()).is_ok();
    assert!(castable(&s, other));
    assert!(!castable(&s, returned));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(castable(&s, returned));
    assert!(!s.visible_to(returned, P1));
}

/// Rules 607.2d / 614.12a: "As this enters, choose two abilities from among
/// first strike, vigilance, and lifelink. Humans you control have each of
/// the chosen abilities": one of the three pairs, asked and shown in words.
/// The choice isn't copiable (707.2): a copy makes its own.
#[test]
fn two_abilities_chosen_as_it_enters() {
    use Keyword::{FirstStrike, Lifelink, Vigilance};
    let chief = |id: &str| {
        Ability::as_enters_choose_abilities(
            2,
            &[FirstStrike, Vigilance, Lifelink],
            ObjectFilter::creature().you_control(),
        )
        .into_iter()
        .fold(
            CardDefinition::creature(OracleId::new(id), id, "{0}", &["Human"], 3, 4),
            |c, a| c.with_ability(a),
        )
    };
    let clone = CardDefinition::creature(OracleId::new("test-clone"), "Clone", "{0}", &[], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: Default::default(),
            then: None,
        }));
    let s = Scenario::new()
        .card_in_hand(P0, chief("Chief"))
        .card_in_hand(P1, clone)
        .library(P1, &[FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Chief").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_prompt_from_catalog("the abilities", &s);
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    assert_eq!(words.text, "Choose 2 abilities for Chief");
    assert_eq!(
        mtg_engine::queries::choice_labels(&s),
        [
            "first strike and vigilance",
            "first strike and lifelink",
            "vigilance and lifelink"
        ]
    );
    let answer = |option| GameAction::ChooseOption { player: P0, option };
    assert!(apply(&s, answer(3), &ApplyFlags::NONE).is_err());
    let s = act(&s, answer(1));
    let has = |s: &GameState, id: ObjectId| {
        [FirstStrike, Vigilance, Lifelink].map(|k| s.has_keyword(id, k))
    };
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!(has(&s, cub), [true, false, true]);
    assert_eq!(has(&s, theirs), [false; 3]);
    let chief = s.find_on_battlefield_named(P0, "Chief").unwrap();
    let view = &mtg_engine::queries::board_view(&s)[&chief.0];
    assert_eq!(view.chosen, ["chosen abilities: first strike and lifelink"]);
    // The copy.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let card = s.find_in_hand_named(P1, "Clone").unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    let s = choose(&s, P1, vec![chief]);
    let s = option(&s, P1, 2);
    assert_eq!(has(&s, theirs), [false, true, true]);
    assert_eq!(has(&s, cub), [true, false, true]);
}

/// Rules 614.12a / 707.6 / 613.7: a permanent that becomes a copy as it
/// enters, until end of turn, has the copied creature's own "as this enters"
/// choices to make: a permanent to choose, and what to enter as a copy of
/// (that copy has no duration, so it lasts).
#[test]
fn a_permanent_becoming_a_copy_as_it_enters_makes_the_copys_choices() {
    let mirror = CardDefinition::artifact(OracleId::new("test-mirror"), "Test Mirror", "{0}")
        .with_ability(Ability::as_enters_may_choose_object(
            ObjectFilter::creature(),
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::named("chosen"),
                except: CopyExceptions {
                    add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ));
    let creature = |name: &str, ability| {
        CardDefinition::creature(OracleId::new(name), name, "{0}", &["Shapeshifter"], 1, 1)
            .with_ability(ability)
    };
    let warden = creature(
        "Test Warden",
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter: ObjectFilter::permanent(),
            then: None,
            optional: false,
            count: 1,
            any_number: false,
        }),
    );
    let shifter = creature(
        "Test Shifter",
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions::default(),
            then: None,
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, mirror)
        .permanent(P1, warden)
        .permanent(P1, shifter)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let on = |name: &str| s.find_on_battlefield_named(P1, name).unwrap();
    let (warden, shifter, bears) = (on("Test Warden"), on("Test Shifter"), on("Grizzly Bears"));
    let card = s.find_in_hand_named(P0, "Test Mirror").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());

    let chosen = choose(&s, P0, vec![warden]);
    assert!(
        matches!(&chosen.pending, Some(Decision::EnterChooseObject { candidates, optional: false, .. })
            if candidates.contains(&bears)),
        "{:?}",
        chosen.pending
    );
    let chosen = choose(&chosen, P0, vec![bears]);
    assert!(chosen.pending.is_none(), "{:?}", chosen.pending);
    let me = chosen.find_on_battlefield_named(P0, "Test Warden").unwrap();
    assert!(chosen.has_keyword(me, Keyword::Haste));

    let copied = choose(&s, P0, vec![shifter]);
    assert!(
        matches!(copied.pending, Some(Decision::EnterAsCopy { .. })),
        "{:?}",
        copied.pending
    );
    let copied = choose(&copied, P0, vec![bears]);
    assert!(copied.pending.is_none(), "{:?}", copied.pending);
    let me = copied.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let later = advance_until(&copied, |s| s.turn.active_player == P1);
    assert_eq!(later.object(me).unwrap().card.name, "Grizzly Bears");
}

use mtg_engine::effect::{CardDestination, CardSource, RestDestination};

/// Rules 614.1c / 614.12 (Realm Seekers' ruling): "enters with X +1/+1
/// counters, where X is the number of cards in all players' hands", put
/// onto the battlefield from a hand, counts itself: also a card that was
/// returned to the hand from the battlefield this turn.
#[test]
fn rule_614_1c_entering_from_the_hand_counts_itself() {
    let seekers = CardDefinition::creature(
        OracleId::new("test-seekers"),
        "Seekers",
        "{0}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_hand().for_any_player()),
            what: Aggregate::Count,
        },
        condition: None,
    }));
    let bounce = CardDefinition::sorcery(OracleId::new("test-bounce"), "Bounce", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let sneak = CardDefinition::sorcery(OracleId::new("test-sneak"), "Sneak", "{0}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![],
        },
    );
    let enter = |s: &GameState| {
        let sneak = s.find_in_hand_named(P0, "Sneak").unwrap();
        let s = resolve_top(&cast_from(s, P0, sneak, vec![], Payment::default()).unwrap());
        let s = choose(&s, P0, vec![s.find_in_hand_named(P0, "Seekers").unwrap()]);
        let seekers = s.find_on_battlefield_named(P0, "Seekers").unwrap();
        s.object(seekers)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let s = Scenario::new()
        .card_in_hand(P0, seekers.clone())
        .card_in_hand(P0, sneak.clone())
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(enter(&s), 2, "itself and the opponent's card");

    let s = Scenario::new()
        .permanent(P0, seekers)
        .card_in_hand(P0, bounce)
        .card_in_hand(P0, sneak)
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let bounce = s.find_in_hand_named(P0, "Bounce").unwrap();
    let seekers = s.find_on_battlefield_named(P0, "Seekers").unwrap();
    let back = vec![Target::Object(seekers)];
    let s = resolve_top(&cast_from(&s, P0, bounce, back, Payment::default()).unwrap());
    assert_eq!(enter(&s), 2);
}

/// Rules 614.12a / 107.1: "as this creature enters, choose a number" is any
/// number from zero up, asked with no upper bound; 607.5a: a permanent that
/// became a copy of it later chose none, and "the chosen number" is then
/// undefined, not zero (`Condition::NumberChosen`).
#[test]
fn rule_607_5a_a_number_chosen_as_it_enters_or_not_at_all() {
    let warden = CardDefinition::creature(
        OracleId::new("test-warden"),
        "Warden",
        "{0}",
        &["Cleric"],
        2,
        2,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Number {
        min: 1,
        max: None,
    }))
    .with_ability(Ability::as_long_as(
        Condition::NumberChosen,
        StaticAbility::CantBeCast {
            spells: ObjectFilter::spell().mana_value_amount(Amount::ChosenNumber),
        },
    ));
    let free = || {
        CardDefinition::sorcery(OracleId::new("test-free"), "Free", "{0}")
            .spell(vec![], Effect::draw(0))
    };
    let mimic = CardDefinition::sorcery(OracleId::new("test-mimic"), "Mimic", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::BecomeCopy {
            what: Objects::Target(0),
            of: Objects::Target(1),
            except: Default::default(),
            keep_this_ability: false,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, warden)
        .card_in_hand(P0, mimic)
        .card_in_hand(P0, free())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hand = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    let cast = |s: &GameState, name: &str, targets: Vec<Target>| {
        cast_from(s, P0, hand(s, name), targets, Payment::from_pool())
    };
    let asked = resolve_top(&cast(&s, "Warden", vec![]).unwrap());
    assert!(matches!(
        asked.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Number { min: 1, max: None },
            ..
        })
    ));
    assert_eq!(
        mtg_engine::queries::pending_description(&asked)
            .unwrap()
            .text,
        "Choose a number, 1 or more, for Warden"
    );
    let zero = GameAction::ChooseOption {
        player: P0,
        option: 0,
    };
    assert!(apply(&asked, zero, &ApplyFlags::NONE).is_err());
    let s = option(&asked, P0, 1);
    let bolt = |s: &GameState| cast(s, "Lightning Bolt", vec![Target::Player(P1)]);
    assert!(bolt(&s).is_err(), "mana value 1 was chosen");
    let high = option(&asked, P0, 1_000_000);
    assert!(bolt(&high).is_ok());

    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let warden = s.find_on_battlefield_named(P0, "Warden").unwrap();
    let copied = resolve_top(
        &cast(
            &s,
            "Mimic",
            vec![Target::Object(bears), Target::Object(warden)],
        )
        .unwrap(),
    );
    assert_eq!(copied.characteristics(bears).unwrap().name, "Warden");
    assert!(
        cast(&copied, "Free", vec![]).is_ok(),
        "the copy chose no number: mana value 0 isn't it"
    );
}

/// Rules 614.1c / 614.12a: "You may have this land enter tapped. If you do,
/// you get two rad counters": asked as it enters, however it does. The
/// effect follows only from that choice, not from entering tapped for
/// another reason, and it never becomes tapped (110.5b).
#[test]
fn rule_614_1c_you_may_have_this_enter_tapped_if_you_do() {
    let base = || {
        let mut c = CardDefinition::artifact(OracleId::new("test-base"), "Base", "{0}");
        c.types = vec![CardType::Land];
        c.mana_cost = None;
        c.with_ability(Ability::Static(StaticAbility::MayEnterTapped {
            then: Box::new(Effect::rad_counters(PlayerRef::Controller, 2)),
        }))
    };
    let watcher = CardDefinition::artifact(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::permanent()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a permanent becomes tapped, you gain 1 life."),
        );
    let slow = CardDefinition::artifact(OracleId::new("test-slow"), "Slow", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
        }),
    );
    let play = |s: &GameState| {
        let land = s.find_in_hand_named(P0, "Base").unwrap();
        let s = apply(
            s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
        .unwrap();
        assert!(matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::MayEnterTapped,
                ..
            })
        ));
        s
    };
    let is = |s: &GameState| {
        let land = s.find_on_battlefield_named(P0, "Base").unwrap();
        let rad = s.player(P0).counter(&CounterKind::rad());
        (s.object(land).unwrap().tapped, rad)
    };
    let start = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, base());
    let s = play(&start.clone().build());
    assert_prompt_readable("the land", &s);
    assert_prompt_from_catalog("the land", &s);
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let yes = option(&s, P0, 1);
    assert_eq!(is(&yes), (true, 2));
    assert!(yes.stack.is_empty(), "it entered tapped");
    assert_eq!(is(&option(&s, P0, 0)), (false, 0));
    // It enters tapped anyway.
    let s = play(&start.permanent(P1, slow).build());
    assert_eq!(is(&option(&s, P0, 0)), (true, 0));
    assert_eq!(is(&option(&s, P0, 1)), (true, 2));
    // Put onto the battlefield with another: each is asked for.
    let both = CardDefinition::sorcery(OracleId::new("test-both"), "Both", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            owner_controls: true,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, base())
        .card_in_graveyard(P0, base())
        .card_in_hand(P0, both)
        .build();
    let card = s.find_in_hand_named(P0, "Both").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = option(&option(&s, P0, 1), P0, 0);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let mut tapped: Vec<bool> = s
        .permanents()
        .filter(|o| o.card.name == "Base")
        .map(|o| o.tapped)
        .collect();
    tapped.sort();
    assert_eq!(tapped, [false, true]);
    assert_eq!(s.player(P0).counter(&CounterKind::rad()), 2);
}

/// Rules 614.12a / 101.4 / 607.2d: "As this enters, each player chooses [A]
/// or [B]": the active player first, whoever controls it; "creatures
/// controlled by players who chose [A]" go by its own choices, and a
/// permanent that becomes a copy of it has none.
#[test]
fn each_player_chooses_a_word_as_it_enters() {
    let creatures_of =
        |word| ObjectFilter::creature().controlled_by(ControllerFilter::ChoseWord(word));
    let judge = CardDefinition::enchantment(OracleId::new("test-judge"), "Judge", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::WordOfEachPlayer))
        .with_ability(Ability::anthem(creatures_of(0), 3, 0))
        .with_ability(Ability::anthem(creatures_of(1), 0, 3));
    let bring = CardDefinition::instant(OracleId::new("test-bring"), "Bring", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P1, bring)
        .card_in_hand(P1, judge)
        .build();
    let bears = [P0, P1].map(|p| s.find_on_battlefield(p, &BEAR_CUB).unwrap());
    let card = s.find_in_hand_named(P1, "Bring").unwrap();
    let s = act(&s, GameAction::pass(P0));
    let mut s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    for (player, word) in [(P0, 1), (P1, 0)] {
        let Some(Decision::EnterChoice {
            player: asked,
            kind: EnterChoiceKind::WordOfEachPlayer,
            ..
        }) = &s.pending
        else {
            panic!("{:?}", s.pending)
        };
        assert_eq!(*asked, player);
        let answer = |player, option| GameAction::ChooseOption { player, option };
        assert!(apply(&s, answer(player, 2), &ApplyFlags::NONE).is_err());
        s = act(&s, answer(player, word));
    }
    assert!(s.pending.is_none());
    assert_eq!(bears.map(|b| pt(&s, b)), [(2, 5), (5, 2)]);
}

/// Rules 614.1c / 707.5 / 607.2a: "As this enters, you may exile a card. If
/// you do, it enters as a copy of that card": the copied card's own "as this
/// enters" choice is made too, and its "exiled with this" isn't that card.
#[test]
fn it_enters_as_a_copy_of_what_it_exiled() {
    let mimic = CardDefinition::creature(
        OracleId::new("test-exiling-mimic"),
        "Mimic",
        "{0}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::AsEntersChooseObject {
        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        optional: true,
        count: 1,
        any_number: false,
        then: Some(Box::new(Effect::seq(vec![
            Effect::exile(Objects::named("chosen")).named("exiled"),
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::named("exiled"),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: false,
            },
        ]))),
    }));
    let picky =
        CardDefinition::creature(OracleId::new("test-picky"), "Picky", "{0}", &["Bear"], 2, 2)
            .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
            .with_ability(Ability::when_enters(Effect::gain_life(5)));
    let s = Scenario::new()
        .card_in_hand(P0, mimic)
        .card_in_graveyard(P0, picky)
        .build();
    let card = s.find_in_hand_named(P0, "Mimic").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChooseObject { .. })
    ));
    let picky = s.player(P0).graveyard[0];

    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert!(declined.find_on_battlefield_named(P0, "Mimic").is_some());

    let s = choose(&s, P0, vec![picky]);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Color,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let copy = s.find_on_battlefield_named(P0, "Picky").unwrap();
    let copy = s.object(copy).unwrap();
    assert_eq!(copy.chosen_color, Some(Color::Red));
    assert!(copy.exiled_with.is_empty());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).life, 25);
}
