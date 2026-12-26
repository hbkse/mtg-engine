//! Choices that name or are made by players: "as this enters, choose a
//! player / an opponent" and "the chosen player" (rules 614.12a, 607.2d),
//! and choices another player makes for a spell or ability (601.2c,
//! 608.2d, 700.2e, 700.3).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::effect::{CardDestination, CardSource, RestDestination};

use mtg_engine::event::{EventFilter, EventKind, EventPredicate, Window};

use mtg_engine::target::{ControllerFilter, Predicate, Together};

use mtg_engine::turn::Step;

use mtg_engine::*;

/// Casts an inline card from P0's hand (costing {0}) and resolves it.
fn cast_and_resolve(s: &GameState, card: CardDefinition) -> GameState {
    let name = card.name.clone();
    let s = Scenario::new().card_in_hand(P0, card).add_to(s);
    let card = s.find_in_hand_named(P0, &name).unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// "At the beginning of the chosen player's upkeep, this artifact deals X
/// damage to that player, where X is the number of cards in their hand
/// minus 4."
fn vise() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vise"), "Test Vise", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ChosenPlayer)),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ChosenPlayer),
                amount: Amount::Minus(
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .controlled_by(ControllerFilter::ChosenPlayer),
                        ),
                        what: Aggregate::Count,
                    }),
                    Box::new(Amount::Fixed(4)),
                ),
            },
        ))
}

/// Rules 614.12a / 607.2d: "as this enters, choose an opponent" (with one
/// opponent, there's nothing to choose); "the chosen player's upkeep" and
/// "that player" refer to them.
#[test]
fn the_chosen_opponent_is_the_one_its_abilities_refer_to() {
    let s = Scenario::new()
        .unknown_hand(P1, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast_and_resolve(&s, vise());
    assert!(s.pending.is_none(), "one opponent: no choice to make");
    let vise = s.find_on_battlefield_named(P0, "Test Vise").unwrap();
    assert_eq!(s.object(vise).unwrap().chosen_player, Some(P1));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "six cards in hand, minus four");
    assert_eq!(s.player(P0).life, 20);
}

/// "Whenever this creature is dealt damage, it deals that much damage to
/// the chosen player. {T}: This creature deals 1 damage to itself."
fn doll() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-doll"),
        "Test Doll",
        "{0}",
        &["Construct"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Player))
    .with_ability(Ability::triggered(
        Trigger::dealt_damage(ObjectFilter::attached_self()),
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::ChosenPlayer),
            amount: Amount::EventAmount,
        },
    ))
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::attached_self()),
            amount: Amount::Fixed(1),
        },
    ))
}

/// Rule 614.12a: "as this enters, choose a player": any player, the
/// controller included, chosen before it enters (`Decision::ChoosePlayer`).
#[test]
fn a_player_is_chosen_as_it_enters() {
    let s = cast_and_resolve(&Scenario::new().build(), doll());
    let candidates = match &s.pending {
        Some(Decision::ChoosePlayer {
            player: P0,
            candidates,
            chosen_player: true,
            ..
        }) => candidates.clone(),
        other => panic!("expected the player choice, got {other:?}"),
    };
    assert_eq!(candidates, vec![P0, P1]);
    let s = option(&s, P0, 1);
    let doll = s.find_on_battlefield_named(P0, "Test Doll").unwrap();
    assert_eq!(s.object(doll).unwrap().chosen_player, Some(P1));
    let tap = s
        .object(doll)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, doll, tap).build());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        19,
        "the chosen player is dealt that much"
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 613.10: "The chosen player's maximum hand size is four" (402.2):
/// a player static ability given to another player.
#[test]
fn the_chosen_players_maximum_hand_size() {
    let rack = CardDefinition::artifact(OracleId::new("test-rack"), "Test Rack", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::ChosenPlayer,
            ability: Box::new(StaticAbility::MaximumHandSize(Amount::Fixed(4))),
        }));
    let s = cast_and_resolve(&Scenario::new().build(), rack);
    assert_eq!(s.max_hand_size(P1), Some(4));
    assert_eq!(s.max_hand_size(P0), Some(7));
    let _ = FOREST;
}

fn try_name(s: &GameState, player: PlayerId, name: &str) -> Result<GameState, InvalidAction> {
    // The named card may be any card in existence: its definition, which
    // the choice is judged by, is added to the game when it's missing.
    mtg_engine::apply_with_cards(
        s,
        GameAction::ChooseName {
            player,
            name: name.into(),
        },
        &ApplyFlags::NONE,
        &mtg_engine::card_table::Registry,
    )
}

/// Rule 201.4a: "choose a creature card name" / "a nonbasic land card
/// name" / "a card name other than a basic land card name": the name of a
/// card with those characteristics.
#[test]
fn a_card_name_with_characteristics_is_the_name_of_such_a_card() {
    let cases = [
        (
            EnterChoiceKind::CreatureCardName,
            "Lightning Bolt",
            "Bear Cub",
        ),
        (
            EnterChoiceKind::NonbasicLandCardName,
            "Forest",
            "Petrified Hamlet",
        ),
        (
            EnterChoiceKind::NotBasicLandCardName,
            "Forest",
            "Lightning Bolt",
        ),
    ];
    for (kind, wrong, right) in cases {
        let spell = CardDefinition::sorcery(OracleId::new("test-namer"), "Test Namer", "{0}")
            .spell(vec![], Effect::ChooseCardName(kind));
        let s = cast_and_resolve(&Scenario::new().build(), spell);
        assert!(try_name(&s, P0, wrong).is_err(), "{kind:?}: {wrong}");
        assert!(try_name(&s, P0, right).is_ok(), "{kind:?}: {right}");
    }
}

/// Rule 701.20a: "the chosen player reveals each card they draw"
/// (`RevealEachCardDrawn` given with `ForPlayers`): shown to every player
/// as it's drawn, and only for that player.
#[test]
fn the_chosen_player_reveals_each_card_they_draw() {
    let eye = CardDefinition::artifact(OracleId::new("test-eye"), "Test Eye", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::ChosenPlayer,
            ability: Box::new(StaticAbility::RevealEachCardDrawn),
        }))
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
                // Still resolving: the reveal lasts until someone gets
                // priority.
                Effect::ChooseCardName(EnterChoiceKind::CardName),
            ]),
        ));
    let s = Scenario::new()
        .library(P0, &[BEAR_CUB])
        .library(P1, &[LIGHTNING_BOLT])
        .build();
    let s = cast_and_resolve(&s, eye);
    let eye = s.find_on_battlefield_named(P0, "Test Eye").unwrap();
    let draw = s
        .object(eye)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&act(&s, GameAction::activate(P0, eye, draw).build()));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        s.visible_to(bolt, P0),
        "the chosen player's draw is revealed"
    );
    assert!(!s.visible_to(bear, P1), "the controller's isn't");
}

/// Rules 701.20a / 614.12a: "As this enters, each opponent reveals their
/// hand. You choose the name of a nonland card revealed this way": the
/// hands are revealed and only those names may be chosen; with no such
/// card, nothing is chosen.
#[test]
fn a_name_chosen_among_revealed_hands() {
    let arbiter = || {
        CardDefinition::artifact(OracleId::new("test-arbiter"), "Test Arbiter", "{0}").with_ability(
            Ability::as_enters_choose_among_opponents_hands(EnterChoiceKind::NonlandCardName),
        )
    };
    let s = Scenario::new().hand(P1, &[LIGHTNING_BOLT, FOREST]).build();
    let s = cast_and_resolve(&s, arbiter());
    match &s.pending {
        Some(Decision::EnterChoice {
            options, looked, ..
        }) => {
            assert_eq!(options, &vec!["Lightning Bolt".to_string()]);
            assert_eq!(looked.len(), 2);
        }
        other => panic!("expected the name choice, got {other:?}"),
    }
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(s.visible_to(bolt, P0), "revealed");
    assert!(try_name(&s, P0, "Forest").is_err(), "a land");
    assert!(try_name(&s, P0, "Bear Cub").is_err(), "not revealed");
    let s = name(&s, P0, "Lightning Bolt");
    let arb = s.find_on_battlefield_named(P0, "Test Arbiter").unwrap();
    assert_eq!(
        s.object(arb).unwrap().chosen_name.as_deref(),
        Some("Lightning Bolt")
    );

    let s = Scenario::new().hand(P1, &[FOREST]).build();
    let s = cast_and_resolve(&s, arbiter());
    assert!(s.pending.is_none(), "no nonland card revealed: no choice");
    let arb = s.find_on_battlefield_named(P0, "Test Arbiter").unwrap();
    assert_eq!(s.object(arb).unwrap().chosen_name, None);
}

/// Casts an inline card from P0's hand targeting `target` and resolves it.
fn cast_and_resolve_targeting(s: &GameState, card: CardDefinition, target: PlayerId) -> GameState {
    let name = card.name.clone();
    let s = Scenario::new().card_in_hand(P0, card).add_to(s);
    let card = s.find_in_hand_named(P0, &name).unwrap();
    resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// The top card of that player's library.
fn their_top() -> Objects {
    Objects::TopOfLibrary {
        of: PlayerRef::ThatPlayer,
        count: Box::new(Amount::Fixed(1)),
    }
}

/// Rule 608.2d: "target player chooses a card name" (`ChosenBy` around
/// `ChooseCardName`): the named player makes the choice.
#[test]
fn another_player_chooses_a_card_name() {
    let arcanix = CardDefinition::sorcery(OracleId::new("test-arcanix"), "Test Arcanix", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChooseCardName(EnterChoiceKind::CardName)),
            },
        );
    let s = cast_and_resolve_targeting(&Scenario::new().build(), arcanix, P1);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::CardName { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    assert!(try_name(&s, P0, "Forest").is_err(), "not P0's choice");
    let s = name(&s, P1, "Forest");
    assert!(s.pending.is_none());
}

/// Rules 608.2d / 101.4: "Each player chooses a card name. Then each
/// player reveals the top card of their library. If the card a player
/// revealed has the name they chose, that player puts it into their hand.
/// If it doesn't, that player puts it on the bottom of their library."
/// Every name is chosen before any card is revealed, and each player's
/// card is judged by the name that player chose.
#[test]
fn each_player_chooses_a_card_name_then_each_is_judged_by_their_own() {
    let sphinx = CardDefinition::sorcery(OracleId::new("test-sphinx"), "Test Sphinx", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChooseCardName(EnterChoiceKind::CardName)),
                }),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::Reveal(their_top()),
                    Effect::If {
                        condition: Condition::Matches {
                            what: their_top(),
                            filter: ObjectFilter::card_in_library().chosen_name(),
                        },
                        then: Box::new(Effect::ReturnToHand(their_top())),
                        otherwise: Some(Box::new(Effect::PutIntoLibrary {
                            what: their_top(),
                            position: LibraryPosition::Bottom,
                        })),
                    },
                ])),
            },
        ]),
    );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[BEAR_CUB, ISLAND])
        .build();
    let s = cast_and_resolve(&s, sphinx);
    let s = name(&s, P0, "Forest");
    assert!(
        s.player(P0).library.iter().all(|c| !s.visible_to(*c, P1)),
        "nothing is revealed before every name is chosen"
    );
    let s = name(&s, P1, "Lightning Bolt");
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "P0 named it");
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_none(), "P1 didn't");
    assert_eq!(
        s.player(P1).library.last(),
        find_in_library(&s, P1, &BEAR_CUB).as_ref()
    );
}

/// Rules 700.3 / 608.2d: "an opponent separates those cards into two
/// piles" (`ChosenBy` around `SeparatePiles`): the opponent separates, the
/// controller picks.
#[test]
fn an_opponent_separates_the_piles() {
    let piles = CardDefinition::sorcery(OracleId::new("test-piles"), "Test Piles", "{0}").spell(
        vec![],
        Effect::ChosenBy {
            chooser: PlayerRef::EachOpponent,
            effect: Box::new(Effect::separate_piles(
                CardSource::TopOfLibrary(2),
                PlayerRef::Controller,
                CardDestination::Hand,
                CardDestination::Graveyard,
            )),
        },
    );
    let s = Scenario::new().library(P0, &[FOREST, ISLAND]).build();
    let s = cast_and_resolve(&s, piles);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice:
                EffectChoice::SeparatePiles {
                    cards, chooser: P0, ..
                },
            ..
        }) => cards.clone(),
        other => panic!("expected P1 to separate, got {other:?}"),
    };
    let s = choose(&s, P1, cards);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChoosePile { .. },
            ..
        })
    ));
}

/// Rules 700.3 / 401.4: "an opponent separates those cards into two piles.
/// Put one pile into your hand and the other on the bottom of your library
/// in any order": the controller picks the pile for their hand, then orders
/// the other pile (their own cards) as it goes to the bottom.
#[test]
fn rule_401_4_the_unchosen_pile_goes_to_the_bottom_in_any_order() {
    let piles = CardDefinition::sorcery(OracleId::new("test-bottom-piles"), "Bottom Piles", "{0}")
        .spell(
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::separate_piles(
                    CardSource::TopOfLibrary(3),
                    PlayerRef::Controller,
                    CardDestination::Hand,
                    CardDestination::BottomOfLibraryAnyOrder,
                )),
            },
        );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = cast_and_resolve(&s, piles);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![forest]);
    // P0 takes the Forest; the Island and Swamp go to the bottom, in the
    // order P0 names (the first named ends up on top of the two).
    let s = option(&s, P0, 0);
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::OrderCards {
                    cards,
                    bottom: true,
                },
            ..
        }) => assert_eq!(cards.len(), 2),
        other => panic!("expected P0 to order the bottom pile, got {other:?}"),
    }
    let s = choose(&s, P0, vec![swamp, island]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    let names: Vec<String> = library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, ["Mountain", "Swamp", "Island"]);
}

/// Rule 700.3: with one card in the pile put on the bottom, it simply goes
/// there (nothing to order).
#[test]
fn rule_700_3_a_one_card_pile_goes_to_the_bottom() {
    let piles = CardDefinition::sorcery(OracleId::new("test-bottom-piles"), "Bottom Piles", "{0}")
        .spell(
            vec![],
            Effect::separate_piles(
                CardSource::TopOfLibrary(3),
                PlayerRef::Controller,
                CardDestination::BottomOfLibraryAnyOrder,
                CardDestination::Hand,
            ),
        );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = cast_and_resolve(&s, piles);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    let library = &s.player(P0).library;
    assert_eq!(
        s.object(*library.last().unwrap()).unwrap().card.name,
        "Forest"
    );
}

/// Rules 700.3 / 608.2d: piles the instructions made ("exile the top card
/// in a face-down pile, then the top two in another"): the controller turns
/// one face up (406.3: it stays the same object, now seen by all), then an
/// opponent chooses one; it goes to the controller's hand, the other to the
/// graveyard.
#[test]
fn an_opponent_chooses_between_piles_already_made() {
    let piles = CardDefinition::sorcery(OracleId::new("test-made-piles"), "Test Made Piles", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                })
                .named("exiled next"),
                // Rule 406.3: "turn a pile of your choice face up".
                Effect::ChoosePile {
                    piles: [Objects::named("exiled"), Objects::named("exiled next")],
                    chooser: PlayerRef::Controller,
                    chosen: CardDestination::FaceUp,
                    other: CardDestination::Stay,
                    add_to_chosen: false,
                },
                Effect::ChoosePile {
                    piles: [Objects::named("exiled"), Objects::named("exiled next")],
                    chooser: PlayerRef::EachOpponent,
                    chosen: CardDestination::Hand,
                    other: CardDestination::Graveyard,
                    add_to_chosen: false,
                },
            ]),
        );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = cast_and_resolve(&s, piles);
    let s = option(&s, P0, 0);
    let piles = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChoosePile { piles, .. },
            ..
        }) => piles.clone(),
        other => panic!("expected P1 to choose a pile, got {other:?}"),
    };
    assert_eq!((piles[0].len(), piles[1].len()), (1, 2));
    assert!(!s.object(piles[0][0]).unwrap().face_down, "turned face up");
    assert!(s.visible_to(piles[0][0], P1));
    assert!(s.object(piles[1][0]).unwrap().face_down);
    let s = option(&s, P1, 1);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.exile.is_empty());
}

/// Rules 205.2a / 608.2d: "Look at the top five cards of your library. For
/// each card type among noncreature spells you've cast this turn, you may
/// put a card of that type from among them into your hand": one card per
/// type, each type filled once (an artifact creature fills the artifact
/// slot only), none of a type not cast; a creature spell adds no type.
#[test]
fn one_card_for_each_card_type_among_spells_cast_this_turn() {
    let looker =
        CardDefinition::artifact(OracleId::new("test-type-looker"), "Test Type Looker", "{0}")
            .with_ability(Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![Together::OnePerCardTypeAmongEvents {
                        event: Box::new(EventFilter::cast(
                            Who::You,
                            ObjectFilter::spell().not_type(CardType::Creature),
                        )),
                        window: Window::ThisTurn,
                    }],
                },
            ));
    let s = Scenario::new()
        .permanent(P0, looker)
        .hand(P0, &[LIGHTNING_BOLT, SOL_RING, GRIZZLY_BEARS])
        .library(P0, &[SHOCK, OPT, ORNITHOPTER, DIVINATION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let looker = s.find_on_battlefield_named(P0, "Test Type Looker").unwrap();
    let s = resolve_top(&activate(&s, P0, looker, 0, vec![], Payment::default()).unwrap());
    let top = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let try_choose = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_choose(vec![top(&SHOCK), top(&OPT)]).is_err(),
        "one instant"
    );
    assert!(
        try_choose(vec![top(&DIVINATION)]).is_err(),
        "no sorcery was cast"
    );
    assert!(
        try_choose(vec![top(&GRIZZLY_BEARS)]).is_err(),
        "a creature adds no type"
    );
    let s = try_choose(vec![top(&SHOCK), top(&ORNITHOPTER)]).unwrap();
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Rules 614.12a / 607.2d / 604.3: "As this creature enters, choose a
/// number between 0 and 7. At the beginning of your upkeep, you may choose
/// a number between 0 and 7. Its power is equal to the last chosen number
/// and its toughness is equal to 7 minus that number" (Shapeshifter).
#[test]
fn a_number_chosen_as_it_enters_and_again_later() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 6)
        .hand(P0, &[SHAPESHIFTER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHAPESHIFTER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 8
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "0 to 7"
    );
    let s = option(&s, P0, 5);
    let shifter = s.find_on_battlefield(P0, &SHAPESHIFTER).unwrap();
    assert_eq!((s.power(shifter), s.toughness(shifter)), (Some(5), Some(2)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1); // yes, choose
    let s = option(&s, P0, 1);
    assert_eq!((s.power(shifter), s.toughness(shifter)), (Some(1), Some(6)));
}

/// Rules 608.2d / 305.7 / 611.2c: "Target land becomes the basic land type
/// of your choice until end of turn" (Mystic Compass): the land's land type
/// is set to the chosen one, so it has that type's mana ability only.
#[test]
fn a_land_becomes_the_basic_land_type_chosen_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_COMPASS, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let compass = s.find_on_battlefield(P0, &MYSTIC_COMPASS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, compass, 0)
            .targets(vec![Target::Object(forest)])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::BasicLandType,
            ..
        })
    ));
    assert!(try_name(&s, P0, "Wastes").is_err());
    let s = name(&s, P0, "Island");
    let c = s.characteristics(forest).unwrap();
    assert_eq!(c.subtypes, vec!["Island".to_string()]);
    assert_eq!(c.abilities, vec![Ability::tap_for_mana(ManaType::Blue)]);
}

/// Rules 608.2d / 105.3 / 611.2c: "Target creature becomes the color or
/// colors of your choice until end of turn" (Scuttlemutt).
#[test]
fn a_creature_becomes_the_colors_chosen_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[SCUTTLEMUTT, BEAR_CUB])
        .build();
    let mutt = s.find_on_battlefield(P0, &SCUTTLEMUTT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ability = s
        .abilities_of(mutt)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if !x.mana_ability))
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, mutt, ability)
            .targets(vec![Target::Object(cub)])
            .build(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 0
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "at least one color"
    );
    let s = option(&s, P0, 0b01010); // blue and red
    assert_eq!(
        s.characteristics(cub).unwrap().colors,
        vec![Color::Blue, Color::Red]
    );
}

/// Rules 121.1 / 608.2d: "each player draws up to seven cards" (Diminishing
/// Returns): each player chooses how many (`ChooseNumber` made by that
/// player) and draws that many.
#[test]
fn each_player_draws_up_to_seven_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 4)
        .hand(P0, &[DIMINISHING_RETURNS, FOREST])
        .hand(P1, &[ISLAND])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIMINISHING_RETURNS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 10);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Number {
                min: 0,
                max: Some(7),
                ..
            },
            ..
        })
    ));
    let s = option(&s, P0, 7);
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P1,
                option: 8
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P1, 2);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).library.len(), 19);
}

/// Rules 701.26a / 608.2d / 120.3: "Tap all untapped Wolf creatures you
/// control. Each Wolf tapped this way deals damage equal to its power to
/// target creature. That creature deals damage equal to its power divided
/// as its controller chooses among any number of those Wolves" (Master of
/// the Wild Hunt): only the Wolves this tapped deal damage, and the target's
/// controller divides its damage among them.
#[test]
fn damage_divided_by_another_player_among_the_permanents_tapped_this_way() {
    let wolf =
        |id: &str| CardDefinition::creature(OracleId::new(id), "Test Wolf", "{0}", &["Wolf"], 2, 2);
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_THE_WILD_HUNT])
        .permanent(P0, wolf("test-wolf-a"))
        .permanent(P0, wolf("test-wolf-b"))
        .permanent_tapped(P0, wolf("test-wolf-c"))
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let master = s.find_on_battlefield(P0, &MASTER_OF_THE_WILD_HUNT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let tap = s
        .abilities_of(master)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, master, tap)
            .targets(vec![Target::Object(angel)])
            .build(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice:
                EffectChoice::DivideDamage {
                    candidates, amount, ..
                },
            ..
        }) => {
            assert_eq!(*amount, 4, "the Angel's power");
            candidates.clone()
        }
        other => panic!("expected P1 to divide the damage, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "the Wolves tapped this way");
    assert_eq!(s.object(angel).unwrap().damage, 4, "2 from each Wolf");
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![candidates[0]; 3],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "all 4 must be divided"
    );
    let s = choose(
        &s,
        P1,
        vec![candidates[0], candidates[0], candidates[1], candidates[1]],
    );
    let alive: Vec<_> = candidates
        .iter()
        .filter(|w| s.object(**w).is_some())
        .collect();
    assert!(alive.is_empty(), "2 damage each: both 2/2 Wolves die");
}

/// Rules 608.2d / 208.1: "put any number of creature cards with different
/// powers from among them into your hand": two cards with the same power
/// can't be chosen together; cards with different powers can.
#[test]
fn chosen_cards_with_different_powers() {
    let spell = CardDefinition::sorcery(OracleId::new("Test Powers"), "Test Powers", "{0}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Hand,
            rest: mtg_engine::effect::RestDestination::BottomOfLibraryRandomOrder,
            together: vec![Together::DifferentPowers],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Powers").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let refused = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![bears, cub],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "both have power 2");
    let s = choose(&s, P0, vec![bears, elves]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(find_in_library(&s, P0, &BEAR_CUB).is_some());
}

/// "Target opponent reveals their hand. You choose from it a nonland card
/// with mana value 3 or less and a card with mana value 4 or greater. That
/// player discards those cards."
fn cheap_and_expensive_discard() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-cheap-and-expensive"),
        "Cheap and Expensive",
        "{0}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand(),
            min: 2,
            max: 2,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![Together::EachMatchesADifferent(vec![
                ObjectFilter::card_in_hand()
                    .not_type(CardType::Land)
                    .with(Predicate::ManaValue {
                        min: None,
                        max: Some(3),
                    }),
                ObjectFilter::card_in_hand().with(Predicate::ManaValue {
                    min: Some(4),
                    max: None,
                }),
            ])],
        },
    )
}

/// The `min` and `max` of the pending card choice.
fn card_choice_bounds(s: &GameState) -> (usize, usize) {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { min, max, .. },
            ..
        }) => (*min, *max),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Rules 608.2d / 609.3 / 101.4: "you choose from [their hand] a nonland
/// card with mana value 3 or less and a card with mana value 4 or
/// greater": with only a cheap nonland card and a land in that hand, one
/// card meets a description, so the choice is of that one (as much as can
/// be done); with neither, of none. The choice offered always has an
/// accepted answer.
#[test]
fn rule_609_3_a_card_for_each_description_from_a_hand_as_many_as_can_be() {
    let s = Scenario::new()
        .card_in_hand(P0, cheap_and_expensive_discard())
        .hand(P1, &[OPT, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Cheap and Expensive").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(
        card_choice_bounds(&s),
        (1, 1),
        "only Opt meets a description"
    );
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    for wrong in [vec![opt, forest], vec![forest], vec![]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: wrong.clone()
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{wrong:?}"
        );
    }
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_graveyard(P1, &OPT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());

    // Two lands: no card meets either description; nothing is discarded.
    let s = Scenario::new()
        .card_in_hand(P0, cheap_and_expensive_discard())
        .hand(P1, &[FOREST, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Cheap and Expensive").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    if s.pending.is_some() {
        assert_eq!(card_choice_bounds(&s), (0, 0));
    }
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Rules 700.3 / 700.3c / 701.21a: "separate all permanents target player
/// controls into two piles. That player sacrifices all permanents in the
/// pile of their choice": the controller separates the permanents (which
/// stay on the battlefield), that player picks a pile and sacrifices it.
#[test]
fn piles_of_permanents_and_the_chosen_pile_is_sacrificed() {
    let piles = CardDefinition::sorcery(
        OracleId::new("test-permanent-piles"),
        "Permanent Piles",
        "{0}",
    )
    .spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::separate_piles(
                CardSource::PermanentsOf(PlayerRef::Target(0)),
                PlayerRef::Target(0),
                CardDestination::Stay,
                CardDestination::Stay,
            )
            .named("pile"),
            Effect::sacrifice_by(Objects::named("pile"), PlayerRef::Target(0)),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, piles)
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Permanent Piles").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::SeparatePiles {
                    cards, chooser: P1, ..
                },
            ..
        }) => cards.clone(),
        other => panic!("expected P0 to separate P1's permanents, got {other:?}"),
    };
    assert_eq!(cards.len(), 3, "only P1's permanents");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    // P1 picks the pile of the other two: those are sacrificed.
    let s = option(&s, P1, 1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// "Starting with you, each player separates all permanents they control
/// into three piles. Then each player chooses one of their piles at random
/// and sacrifices those permanents."
fn three_piles_at_random() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-random-piles"), "Random Piles", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(
                        Effect::separate_piles(
                            CardSource::PermanentsOf(PlayerRef::ThatPlayer),
                            PlayerRef::ThatPlayer,
                            CardDestination::Stay,
                            CardDestination::Stay,
                        )
                        .into_piles(3)
                        .pile_chosen_at_random()
                        .pile_added_to_chosen(),
                    ),
                }),
            }
            .named("pile"),
            Effect::its_controller_sacrifices(Objects::named("pile")),
        ]),
    )
}

/// Rules 700.3 / 700.3a / 700.3d / 608.2e / 701.21a: each player in turn
/// (starting with the caster) separates their permanents into three piles,
/// one named at a time (the third is the rest); then one pile of each is
/// chosen at random and all the chosen permanents are sacrificed at once.
#[test]
fn rule_700_3_three_piles_each_player_one_chosen_at_random() {
    let s = Scenario::new()
        .card_in_hand(P0, three_piles_at_random())
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, ISLAND, ORNITHOPTER])
        .build();
    let card = s.find_in_hand_named(P0, "Random Piles").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    // P0 first: pile one, then pile two; the rest is pile three.
    let pile_of = |s: &GameState, who: PlayerId, made: usize| match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice:
                EffectChoice::SeparatePiles {
                    cards,
                    piles: 3,
                    made: m,
                    at_random: true,
                    ..
                },
            ..
        }) if *player == who && m.len() == made => cards.clone(),
        other => panic!("expected {who:?} to make pile {}, got {other:?}", made + 1),
    };
    assert_eq!(pile_of(&s, P0, 0).len(), 2, "P0's own permanents");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(
        pile_of(&s, P0, 1),
        vec![bear],
        "the cards not yet in a pile"
    );
    let s = choose(&s, P0, vec![]);
    // P1 next; nothing has been sacrificed yet.
    assert_eq!(pile_of(&s, P1, 0).len(), 3);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![lions, island]);
    let s = choose(&s, P1, vec![]);
    assert!(s.pending.is_none());
    // Exactly one of each player's piles was sacrificed.
    let p0_lost = [&FOREST, &BEAR_CUB].map(|c| s.find_on_battlefield(P0, c).is_none());
    assert!(
        [[true, false], [false, true], [false, false]].contains(&p0_lost),
        "{p0_lost:?}"
    );
    let p1_lost =
        [&SAVANNAH_LIONS, &ISLAND, &ORNITHOPTER].map(|c| s.find_on_battlefield(P1, c).is_none());
    assert!(
        [
            [true, true, false],
            [false, false, true],
            [false, false, false]
        ]
        .contains(&p1_lost),
        "{p1_lost:?}"
    );
    assert_eq!(
        s.player(P0).graveyard.len() + s.player(P1).graveyard.len(),
        p0_lost.iter().chain(&p1_lost).filter(|l| **l).count() + 1,
        "the sacrificed permanents and the spell"
    );
}

/// Rule 700.3d: piles may be empty, and the random choice is among all
/// three: over many seeds each pile (empty ones included) is chosen.
#[test]
fn rule_700_3d_an_empty_pile_may_be_chosen_at_random() {
    let mut lost = [false; 2];
    for seed in 0..40 {
        let mut s = Scenario::new()
            .card_in_hand(P0, three_piles_at_random())
            .battlefield(P0, &[FOREST])
            .build();
        s.rng = mtg_engine::rng::Rng::new(seed);
        let card = s.find_in_hand_named(P0, "Random Piles").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let s = choose(&s, P0, vec![forest]);
        let s = choose(&s, P0, vec![]);
        assert!(s.pending.is_none(), "P1 controls nothing: no piles to make");
        lost[usize::from(s.find_on_battlefield(P0, &FOREST).is_none())] = true;
    }
    assert_eq!(lost, [true, true], "kept sometimes, sacrificed sometimes");
}

/// Rules 700.3 / 608.2d: with three piles and no randomness, the chooser
/// picks any of the three.
#[test]
fn rule_700_3_the_chooser_picks_one_of_three_piles() {
    let piles = CardDefinition::sorcery(OracleId::new("test-three-piles"), "Three Piles", "{0}")
        .spell(
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(
                    Effect::separate_piles(
                        CardSource::TopOfLibrary(3),
                        PlayerRef::Controller,
                        CardDestination::Hand,
                        CardDestination::Graveyard,
                    )
                    .into_piles(3),
                ),
            },
        );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let s = cast_and_resolve(&s, piles);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![forest]);
    let s = choose(&s, P1, vec![island]);
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChoosePile { piles, .. },
            ..
        }) => assert_eq!(piles.len(), 3),
        other => panic!("expected P0 to choose among three piles, got {other:?}"),
    }
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 3
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "there is no fourth pile"
    );
    let s = option(&s, P0, 2);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Rules 608.2d / 205.2a / 607.2d: "choose a card type, then reveal the top
/// two cards of your library; put the cards of the chosen type into your
/// hand": the controller chooses one of the card types as it resolves (an
/// option per type), and the later instruction reads that choice.
#[test]
fn a_card_type_chosen_as_an_ability_resolves() {
    let seer = CardDefinition::sorcery(OracleId::new("test-type-seer"), "Type Seer", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardType,
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(2)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library().chosen_card_type(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, seer)
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .build();
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-type-seer"),
        vec![],
        Payment::default(),
    );
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CardType,
            ..
        })
    ));
    let land = CardType::ALL
        .iter()
        .position(|t| *t == CardType::Land)
        .unwrap();
    let s = option(&s, P0, land);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the land");
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(),
        "not the creature"
    );
}

/// "Choose 1, 2, or 3 at random": nobody chooses (no decision); the number
/// comes from `state.rng` and is read as the chosen number.
#[test]
fn a_number_chosen_at_random() {
    let roll = CardDefinition::sorcery(OracleId::new("test-roll"), "Roll", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseNumberAtRandom { min: 1, max: 3 },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::ChosenNumber,
            },
        ]),
    );
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..30 {
        let s = Scenario::new()
            .seed(seed)
            .card_in_hand(P0, roll.clone())
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("test-roll"),
            vec![],
            Payment::default(),
        ));
        assert!(s.pending.is_none());
        let gained = s.player(P0).life - 20;
        assert!((1..=3).contains(&gained), "{gained}");
        seen.insert(gained);
    }
    assert_eq!(seen.len(), 3);
}

/// Rule 608.2c: "for each creature you control, you may attach an
/// Equipment you control to it": the instruction runs once per object, "it"
/// being each in turn; an Equipment moved onto one of them isn't offered
/// again.
#[test]
fn an_instruction_for_each_of_those_objects() {
    let equip_each = CardDefinition::sorcery(OracleId::new("test-equip-each"), "Equip Each", "{0}")
        .spell(
            vec![],
            Effect::ForEachObject {
                what: Objects::Matching(ObjectFilter::creature().you_control()),
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .subtype("Equipment")
                            .you_control()
                            .with(Predicate::Not(Box::new(Predicate::AttachedTo(Box::new(
                                ObjectFilter::creature().you_control(),
                            ))))),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Attach {
                        what: Objects::named("chosen"),
                        to: Objects::Affected,
                    },
                ])),
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, equip_each)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LEONIN_SCIMITAR, SHORT_SWORD])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let splitter = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    let sword = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-equip-each"),
        vec![],
        Payment::default(),
    ));
    let candidates = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice: {other:?}"),
    };
    assert_eq!(candidates(&s).len(), 2);
    let s = choose(&s, P0, vec![splitter]);
    assert_eq!(candidates(&s), vec![sword], "the Scimitar is taken");
    let s = choose(&s, P0, vec![sword]);
    let hosts = [
        s.object(splitter).unwrap().attached_to,
        s.object(sword).unwrap().attached_to,
    ];
    assert!(hosts.contains(&Some(bears)) && hosts.contains(&Some(cub)));
}

/// Rules 101.4 / 608.2c: "each player loses half their life, then discards
/// half the cards in their hand, then sacrifices half the creatures they
/// control" (Fraying Omnipotence, Pox): each part is one instruction to
/// every player, "that player" being the player it's for, so each one's
/// number is their own; the players choose in turn order and then
/// perform it together.
#[test]
fn each_player_instruction_has_a_per_player_amount() {
    let half = |a: Amount| Amount::Half {
        of: Box::new(a),
        round_up: true,
    };
    let count = |f: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(f),
        what: Aggregate::Count,
    };
    let spell = CardDefinition::sorcery(OracleId::new("test-halving"), "Halving", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: half(Amount::LifeOf(PlayerRef::ThatPlayer)),
            },
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(half(count(
                    ObjectFilter::card_in_hand().controlled_by_that_player(),
                ))),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: half(count(ObjectFilter::creature().controlled_by_that_player())),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[ISLAND])
        .life(P1, 9)
        .build();
    let s = cast_and_resolve(&s, spell);
    assert_eq!(s.player(P0).life, 10);
    assert_eq!(s.player(P1).life, 4, "half of 9, rounded up, is 5");
    // P0 discards 2 of 4; P1 discards their one card.
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.player(P1).hand.is_empty());
    // P0 sacrifices 2 of 3 creatures; P1's one Giant waits for P0's choice.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = choose(&s, P0, vec![bears, lions]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.pending.is_none());
}

/// Rules 608.2d / 110.4: "choose a permanent type. Return all cards of the
/// chosen type from your graveyard to your hand" (Creeping Renaissance):
/// an option per permanent type only (no instant or sorcery).
#[test]
fn rule_110_4_a_permanent_type_chosen_as_a_spell_resolves() {
    let renew = CardDefinition::sorcery(OracleId::new("test-renew"), "Renew", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChoosePermanentType,
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .chosen_card_type(),
            )),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, renew)
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-renew"),
        vec![],
        Payment::default(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PermanentType,
            ..
        })
    ));
    let past_end = GameAction::ChooseOption {
        player: P0,
        option: CardType::PERMANENT_TYPES.len(),
    };
    assert!(apply(&s, past_end, &ApplyFlags::NONE).is_err());
    let creature = CardType::PERMANENT_TYPES
        .iter()
        .position(|t| *t == CardType::Creature)
        .unwrap();
    let s = option(&s, P0, creature);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Rules 608.2d / 205.2a: "choose creature or land": only those two are
/// offered, in the words of the text, and the one chosen is "the chosen
/// type".
#[test]
fn a_card_type_is_chosen_among_those_the_text_names() {
    let way = CardDefinition::sorcery(OracleId::new("test-way"), "Way", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardTypeAmong(vec![CardType::Creature, CardType::Land]),
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .chosen_card_type(),
            )),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, way)
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-way"),
        vec![],
        Payment::default(),
    ));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CardTypeAmong { among },
            ..
        }) if *among == [CardType::Creature, CardType::Land]
    ));
    assert_eq!(mtg_engine::queries::choice_labels(&s), ["Creature", "Land"]);
    let past_end = GameAction::ChooseOption {
        player: P0,
        option: 2,
    };
    assert!(apply(&s, past_end, &ApplyFlags::NONE).is_err());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// "Each player sacrifices an artifact, a creature, an enchantment, a land,
/// and a planeswalker of their choice."
fn sacrifice_one_of_each_type() -> CardDefinition {
    let types = [
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Land,
        CardType::Planeswalker,
    ];
    let each: Vec<ObjectFilter> = types
        .iter()
        .map(|t| ObjectFilter::permanent().with_type(*t))
        .collect();
    CardDefinition::sorcery(
        OracleId::new("test-type-sacrifice"),
        "Type Sacrifice",
        "{0}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::permanent()
                        .controlled_by(ControllerFilter::ThatPlayer)
                        .any_of(each.clone()),
                    count: Amount::Fixed(5),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![Together::EachMatchesADifferent(each)],
                }),
            }
            .named("chosen"),
            Effect::its_controller_sacrifices(Objects::named("chosen")),
        ]),
    )
}

/// Rules 608.2d / 609.3 / 101.4 / 701.21a: "sacrifices an artifact, a
/// creature, ..., and a land": a different permanent for each type, as
/// many types as can be (two lands fill only the land; an artifact
/// creature fills one of its two types); the active player chooses first,
/// then the other player; then all are sacrificed at once.
#[test]
fn rule_609_3_as_many_different_permanents_as_types_can_be_filled() {
    let s = Scenario::new()
        .card_in_hand(P0, sacrifice_one_of_each_type())
        .battlefield(P0, &[FOREST, ISLAND, BEAR_CUB])
        .battlefield(P1, &[ORNITHOPTER, SAVANNAH_LIONS, PLAINS, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Type Sacrifice").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let count_for = |s: &GameState, who: PlayerId| match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseObjects { count, .. },
            ..
        }) if *player == who => *count,
        other => panic!("expected {who:?} to choose, got {other:?}"),
    };
    // P0: a land and the Bear Cub, not both lands.
    assert_eq!(count_for(&s, P0), 2, "a land and a creature");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    for wrong in [vec![forest, island], vec![forest, island, bear], vec![bear]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: wrong
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "one land and one creature"
        );
    }
    let s = choose(&s, P0, vec![island, bear]);
    // Nothing is sacrificed until P1 has chosen too.
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // P1: the Ornithopter as the artifact, the Lions as the creature, and
    // one of the lands.
    assert_eq!(count_for(&s, P1), 3);
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = choose(&s, P1, vec![thopter, lions, plains]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Rules 608.2d / 609.3: when one permanent per type takes every one the
/// player has (an artifact creature as the artifact, a creature), there's
/// nothing to choose: all of them are sacrificed.
#[test]
fn rule_609_3_every_permanent_filling_a_different_type_is_chosen() {
    let s = Scenario::new()
        .card_in_hand(P0, sacrifice_one_of_each_type())
        .battlefield(P1, &[ORNITHOPTER, SAVANNAH_LIONS])
        .build();
    let card = s.find_in_hand_named(P0, "Type Sacrifice").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Rules 701.21a / 119.4 / 101.4: "for each creature, its controller
/// sacrifices it unless they pay X life" (Killing Wave): starting with the
/// active player, each chooses the creatures they pay for, no more than
/// their life pays for; then the life is paid and every other creature is
/// sacrificed.
#[test]
fn rule_701_21a_each_sacrifices_unless_they_pay_life() {
    let wave = CardDefinition::sorcery(OracleId::new("test-wave"), "Wave", "{X}").spell(
        vec![],
        Effect::sacrifice_each_unless_pay_life(ObjectFilter::creature(), Amount::X),
    );
    let s = Scenario::new()
        .card_in_hand(P0, wave)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS])
        .life(P1, 9)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_x(
        &s,
        P0,
        &OracleId::new("test-wave"),
        vec![],
        4,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // P0 (active) first, up to all of theirs (20 life).
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChooseObjects { .. },
            ..
        }) => {}
        other => panic!("expected P0 to choose, got {other:?}"),
    }
    let p0_bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![p0_bears]);
    // P1 has 9 life: two creatures at most.
    let p1 = |c: &OracleId| s.find_on_battlefield(P1, c).unwrap();
    let three = vec![p1(&GRIZZLY_BEARS), p1(&BEAR_CUB), p1(&SAVANNAH_LIONS)];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: three.clone(),
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "12 life is more than 9"
    );
    let s = choose(&s, P1, three[..2].to_vec());
    assert_eq!(s.player(P0).life, 16);
    assert_eq!(s.player(P1).life, 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Rules 608.2d / 107.1: "an amount of damage of your choice" (Volcano
/// Hellion): a number with no maximum; the decision says so, and any
/// number from the minimum up is accepted.
#[test]
fn rule_608_2d_choose_a_number_with_no_maximum() {
    let spell = CardDefinition::sorcery(OracleId::new("test-any-amount"), "Test Any Amount", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseNumber { min: 0, max: None },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::ChosenNumber,
                },
            ]),
        );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Test Any Amount").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number {
                min: 0,
                max: None,
                ..
            },
            ..
        })
    ));
    assert_prompt_readable("no maximum", &s);
    let s = option(&s, P0, 1000);
    assert_eq!(s.player(P0).life, 1020);
}

/// Rules 608.2d / 205.3m / 205.1a: "choose a creature type other than Wall.
/// Target creature becomes that type until end of turn."
#[test]
fn a_creature_type_other_than_some() {
    let selection = CardDefinition::enchantment(OracleId::new("Selection"), "Selection", "{0}")
        .with_ability(
            Ability::activated(
                vec![],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::choose_creature_type_other_than(&["Wall"]),
                    Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("become"),
        );
    let golem = CardDefinition::creature(
        OracleId::new("Golem"),
        "Golem",
        "{0}",
        &["Golem", "Equipment"],
        1,
        1,
    )
    .also_type(CardType::Artifact);
    let s = Scenario::new()
        .permanent(P0, selection)
        .permanent(P0, golem)
        .build();
    let selection = s.find_on_battlefield_named(P0, "Selection").unwrap();
    let golem = s.find_on_battlefield_named(P0, "Golem").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            selection,
            ability_index(&s, selection, "become"),
            vec![Target::Object(golem)],
            Payment::default(),
        )
        .unwrap(),
    );
    let named = |n: &str| {
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: n.to_string(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(named("Wall").is_err());
    assert!(named("wall").is_err());
    assert!(named("Island").is_err());
    let s = named("Elf").unwrap();
    // The artifact type stays.
    let chars = s.characteristics(golem).unwrap();
    assert!(chars.has_subtype("Elf") && chars.has_subtype("Equipment"));
    assert!(!chars.has_subtype("Golem"));
}

use mtg_engine::state::DelayedAt;

/// Rules 101.4 / 700.3 / 700.3c: "each player separates all lands they
/// control into two piles. For each player, one of their piles is chosen by
/// one of their opponents": both players separate, the active player first,
/// before any pile is chosen; the chosen piles are destroyed together and
/// the lands of the others tapped.
#[test]
fn every_player_separates_before_any_pile_is_chosen() {
    let theirs = |tracked: bool| {
        let lands = ObjectFilter::permanent()
            .with_type(CardType::Land)
            .with(!Predicate::Controller(ControllerFilter::ThatPlayer));
        let first = Predicate::Is(Objects::named("pile"));
        Objects::Matching(lands.with(if tracked { first } else { !first }))
    };
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let card = CardDefinition::sorcery(OracleId::new("test-divide"), "Test Divide", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(
                        Effect::separate_piles(
                            CardSource::Matching(lands().controlled_by_that_player()),
                            PlayerRef::EachOtherThanThatPlayer,
                            CardDestination::Stay,
                            CardDestination::Stay,
                        )
                        .pile_chosen_later(),
                    ),
                }),
            }
            .named("pile"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChoosePile {
                    piles: [theirs(true), theirs(false)],
                    chooser: PlayerRef::ThatPlayer,
                    chosen: CardDestination::Stay,
                    other: CardDestination::Stay,
                    add_to_chosen: true,
                }),
            }
            .named("pile next"),
            Effect::Destroy(Objects::named("pile next")),
            Effect::Tap(Objects::Matching(
                lands().other_than(Objects::named("pile next")),
            )),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ISLAND])
        .battlefield(P1, &[SWAMP, MOUNTAIN, PLAINS])
        .build();
    let at = |p: PlayerId, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (forest, island) = (at(P0, &FOREST), at(P0, &ISLAND));
    let (swamp, mountain, plains) = (at(P1, &SWAMP), at(P1, &MOUNTAIN), at(P1, &PLAINS));
    let s = cast_and_resolve(&s, card);
    assert_prompt_from_catalog("the first separation", &s);
    let s = choose(&s, P0, vec![forest]);
    let s = choose(&s, P1, vec![]);
    // The active player chooses first (101.4): between P1's two piles, one
    // of them empty (700.3d).
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChoosePile { piles, .. },
        ..
    }) = &s.pending
    else {
        panic!("P0 chooses a pile, got {:?}", s.pending);
    };
    assert!(piles[0].is_empty());
    assert_eq!(piles[1].len(), 3);
    let s = option(&s, P0, 1);
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    for gone in [forest, swamp, mountain, plains] {
        assert!(!s.battlefield.contains(&gone));
    }
    assert!(s.object(island).unwrap().tapped);
}

/// Rules 608.2d / 101.4: "each player secretly chooses a number. Then those
/// numbers are revealed": the second player sees neither the first's number
/// nor any word of it in the log while they choose; then "that player's
/// number" is each player's own.
#[test]
fn numbers_chosen_secretly_are_revealed_together() {
    let card = CardDefinition::sorcery(OracleId::new("test-secrets"), "Test Secrets", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::secretly_choose_numbers(PlayerRef::EachPlayer, 1),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::ChosenNumber,
                }),
            },
        ]),
    );
    let s = cast_and_resolve(&Scenario::new().build(), card);
    let pick = |s: &GameState, player: PlayerId, option: usize| {
        apply(
            s,
            GameAction::ChooseOption { player, option },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&s, P0, 0).is_err(), "at least one");
    assert!(
        pick(&s, P0, usize::MAX).is_err(),
        "no more than the engine counts"
    );
    let s = option(&s, P0, 7);
    assert!(s.log.iter().all(|l| !l.render().contains('7')));
    let known = |view: &GameState| {
        let ctx = &view.paused_resolution.as_ref().unwrap().ctx;
        ctx.secret_numbers.len()
    };
    assert_eq!(known(&s.view_for(P0)), 1);
    assert_eq!(known(&s.view_for(P1)), 0, "P1 doesn't see it");
    let s = option(&s, P1, 2);
    assert!(s.pending.is_none());
    assert!(s.log.iter().any(|l| l.render().contains('7')), "revealed");
    assert_eq!((s.player(P0).life, s.player(P1).life), (13, 18));
}

/// Rules 608.2d / 101.4 / 119.3: players bid life in turn order until the
/// high bid stands; a bid must top the high bid and may be more life than
/// its bidder has (a loss, not a payment, 119.4); the high bidder loses that
/// much and is "that player" for what follows.
#[test]
fn players_bid_life_until_the_high_bid_stands() {
    let card = |players: Vec<PlayerRef>| {
        CardDefinition::sorcery(OracleId::new("test-auction"), "Test Auction", "{0}").spell(
            vec![],
            Effect::BidLife {
                players,
                opening: Amount::Fixed(1),
                then: Box::new(Effect::when(
                    Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::Controller),
                    Effect::draw(1),
                )),
            },
        )
    };
    let start = Scenario::new().unknown_library(P0, 3).build();
    let s = cast_and_resolve(&start, card(vec![PlayerRef::EachPlayerStartingWithYou]));
    assert_prompt_from_catalog("a bid", &s);
    let bid = |s: &GameState, player: PlayerId, option: usize| {
        apply(
            s,
            GameAction::ChooseOption { player, option },
            &ApplyFlags::NONE,
        )
    };
    assert!(bid(&s, P1, 1).is_err(), "that's the high bid already");
    // P1 lets the opening bid stand.
    let stands = option(&s, P1, 0);
    assert!(stands.pending.is_none());
    assert_eq!(stands.player(P0).life, 19);
    assert_eq!(stands.player(P0).hand.len(), 1);
    // P1 tops it, then P0, then P1 with more life than they have.
    let s = option(&s, P1, 3);
    let s = option(&s, P0, 5);
    assert!(bid(&s, P1, 5).is_err());
    let s = option(&s, P1, 25);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, -5);
    assert!(s.player(P0).hand.is_empty());
    // With one player bidding ("you and that spell's controller", both
    // you), their opening bid stands.
    let s = cast_and_resolve(
        &start,
        card(vec![PlayerRef::Controller, PlayerRef::Controller]),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 19);
}

/// Rule 705.2: "flip a coin that many times or until you lose a flip,
/// whichever comes first": never more flips than that, so with every flip
/// won (705.3) it ends, and the game isn't a draw (104.4b).
#[test]
fn a_streak_of_flips_has_a_most() {
    let always = CardDefinition::enchantment(OracleId::new("test-always"), "Always Heads", "{0}")
        .with_ability(Ability::Static(StaticAbility::CoinsComeUpHeads {
            who: Who::You,
        }));
    let streak = |n: i32| {
        CardDefinition::sorcery(OracleId::new("test-streak"), "Test Streak", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::FlipCoinsUntilLost {
                    player: PlayerRef::Controller,
                    at_most: Some(Amount::Fixed(n)),
                }
                .named("wins"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("wins"),
                },
            ]),
        )
    };
    for n in [0, 3] {
        let s = Scenario::new().permanent(P0, always.clone()).build();
        let s = cast_and_resolve(&s, streak(n));
        assert_eq!(s.player(P0).life, 20 + n);
    }
}

/// Rule 603.7a: "at the beginning of the end step of that player's next
/// turn": the first turn of theirs after this one, also when this turn is
/// theirs.
#[test]
fn the_end_step_of_that_players_next_turn() {
    let later = CardDefinition::sorcery(OracleId::new("test-later"), "Test Later", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::delayed(
            DelayedAt::StepOfNextTurnOf(Step::End, PlayerRef::Target(0)),
            Effect::gain_life(3),
        ),
    );
    for (target, turns) in [(P0, 2), (P1, 1)] {
        let s = Scenario::new()
            .turn(3)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .card_in_hand(P0, later.clone())
            .build();
        let card = s.find_in_hand_named(P0, "Test Later").unwrap();
        let s = cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(target)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s.unwrap());
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert_eq!((s.turn.number, s.turn.step), (3 + turns, Step::End));
        assert_eq!(resolve_top(&s).player(P0).life, 23);
    }
}

/// Rule 607.2d: a type chosen for an ability another object granted isn't
/// the type the permanent chose as it entered.
#[test]
fn a_type_chosen_as_an_ability_resolves_keeps_the_entered_one() {
    let lord = CardDefinition::creature(OracleId::new("lord"), "Lord", "{0}", &["Golem"], 1, 1)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType));
    let granter = CardDefinition::enchantment(OracleId::new("granter"), "Granter", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature(),
            ability: Box::new(Ability::activated(
                vec![],
                vec![],
                Effect::Sequence(vec![
                    Effect::ChooseCreatureType,
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                    ),
                ]),
            )),
        }));
    let s = Scenario::new()
        .permanent(P0, granter)
        .card_in_hand(P0, lord)
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Goblin");
    let id = s.find_on_battlefield_named(P0, "Lord").unwrap();
    let ability = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, id, ability, vec![], Payment::default()).unwrap());
    let s = name(&s, P0, "Elf");
    assert_eq!(
        s.characteristics(id).unwrap().subtypes,
        vec!["Elf".to_string()]
    );
    assert_eq!(
        s.object(id).unwrap().chosen_creature_type.as_deref(),
        Some("Goblin")
    );
}

/// Rule 607.2d: a client is shown every choice made for a permanent, both
/// of "choose two basic land types" and "choose two colors".
#[test]
fn rule_607_2d_a_client_sees_both_of_two_choices() {
    let terrain = CardDefinition::enchantment(OracleId::new("terrain"), "Terrain", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::SecondBasicLandType,
        ))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::SecondColor));
    let s = Scenario::new().card_in_hand(P0, terrain).build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = name(&name(&s, P0, "Forest"), P0, "Island");
    let s = option(&option(&s, P0, 0), P0, 1);
    let id = s.find_on_battlefield_named(P0, "Terrain").unwrap();
    assert_eq!(
        queries::board_view(&s)[&id.0].chosen,
        [
            "chosen type: Forest",
            "chosen type: Island",
            "chosen color: white",
            "chosen color: blue"
        ]
    );
}

/// Rules 107.1 / 608.2d: "you start the bidding with a bid of any number":
/// the number chosen first is the opening bid.
#[test]
fn bidding_may_open_with_any_number() {
    let reward = CardDefinition::sorcery(OracleId::new("test-reward"), "Test Reward", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseNumber { min: 0, max: None },
            Effect::BidLife {
                players: vec![PlayerRef::EachPlayerStartingWithYou],
                opening: Amount::ChosenNumber,
                then: Box::new(Effect::draw(0)),
            },
        ]),
    );
    let s = cast_and_resolve(&Scenario::new().build(), reward);
    let s = option(&s, P0, 30);
    assert_eq!(option(&s, P1, 0).player(P0).life, -10);
    assert_eq!(option(&s, P1, 31).player(P1).life, 20, "not yet over");
}

/// Rules 705.2 / 101.4 / 705.3: "each player flips a coin": nobody wins or
/// loses, each player's result is their own, and "each player whose coin
/// comes up tails" act together; a player whose coins come up heads by an
/// effect is never one of them.
#[test]
fn rule_705_2_each_player_flips_a_coin() {
    let always = CardDefinition::enchantment(OracleId::new("test-always"), "Always Heads", "{0}")
        .with_ability(Ability::Static(StaticAbility::CoinsComeUpHeads {
            who: Who::You,
        }));
    let toss = || {
        CardDefinition::sorcery(OracleId::new("test-all-toss"), "Test All Toss", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::EachFlipsCoin {
                    players: vec![PlayerRef::EachPlayer],
                }
                .named("wins"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::named("wins")), 100),
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::CoinCameUpTails,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ]),
        )
    };
    let run = |seed: u64, fixed: bool| {
        let mut b = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB]);
        if fixed {
            b = b.permanent(P0, always.clone());
        }
        let s = cast_and_resolve(&b.build(), toss());
        let lost = |p| s.find_on_battlefield(p, &BEAR_CUB).is_none();
        let (a, b) = (lost(P0), lost(P1));
        assert_eq!(s.player(P0).life, 20 + 100 * (a as i32 + b as i32));
        (a, b)
    };
    let mut seen: Vec<(bool, bool)> = (0..40).map(|seed| run(seed, false)).collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 4, "every pair of results: {seen:?}");
    assert!((0..20).all(|seed| !run(seed, true).0));
    assert!((0..20).any(|seed| run(seed, true).1));
}

/// "If the number is odd" (`Condition::AmountIsOdd`): 0 is even.
#[test]
fn a_number_is_odd_or_even() {
    let s = Scenario::new().build();
    let odd = |n: i32| {
        let card = CardDefinition::sorcery(OracleId::new("test-odd"), "Test Odd", "{0}").spell(
            vec![],
            Effect::when(
                Condition::AmountIsOdd(Amount::Fixed(n)),
                Effect::gain_life(1),
            ),
        );
        cast_and_resolve(&s, card).player(P0).life == 21
    };
    assert_eq!([0, 1, 2, 3].map(odd), [false, true, false, true]);
}

/// Rules 101.4 / 608.2d: "each player chooses a creature type. Destroy all
/// creatures that aren't of a type chosen this way": in turn order, and
/// both types count.
#[test]
fn a_creature_type_chosen_by_each_player() {
    let mercy = CardDefinition::sorcery(OracleId::new("test-mercy"), "Mercy", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChooseCreatureType),
                }),
            },
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().with(
                Predicate::Not(Box::new(Predicate::Source(
                    mtg_engine::target::SourceRelation::TypeChosenThisWay,
                ))),
            ))),
        ]),
    );
    let c = |name: &str, types: &[&str]| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{0}",
            types,
            1,
            1,
        )
    };
    let s = Scenario::new()
        .permanent(P0, c("Elf", &["Elf"]))
        .permanent(P0, c("Goblin", &["Goblin"]))
        .permanent(P1, c("Bird", &["Bird"]))
        .build();
    let s = cast_and_resolve(&s, mercy);
    let s = name(&s, P0, "Elf");
    let s = name(&s, P1, "Bird");
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield_named(P0, "Elf").is_some());
    assert!(s.find_on_battlefield_named(P1, "Bird").is_some());
    assert!(s.find_on_battlefield_named(P0, "Goblin").is_none());
}

/// Rules 406.3 / 700.3: "target opponent looks at them and separates them
/// into two face-down piles": only that player sees the cards; the player
/// choosing a pile doesn't.
#[test]
fn an_opponent_makes_two_face_down_piles() {
    let piles = CardDefinition::sorcery(OracleId::new("test-piles"), "Test Piles", "{0}").spell(
        vec![],
        Effect::ChosenBy {
            chooser: PlayerRef::EachOpponent,
            effect: Box::new(
                Effect::separate_piles(
                    CardSource::TopOfLibrary(3),
                    PlayerRef::Controller,
                    CardDestination::Hand,
                    CardDestination::Graveyard,
                )
                .face_down_piles(),
            ),
        },
    );
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let s = cast_and_resolve(&s, piles);
    let cards = s.player(P0).library.clone();
    let hidden = |s: &GameState| {
        for card in &cards {
            assert!(s.visible_to(*card, P1), "P1 looks at them");
            assert!(!s.knows(*card, P0), "P0 doesn't");
        }
    };
    hidden(&s);
    let s = choose(&s, P1, vec![cards[0]]);
    hidden(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2, "the pile of the other two");
}

/// Rule 607.2d: "the chosen color is red" is about the color chosen as the
/// permanent entered; false with none chosen.
#[test]
fn a_condition_on_which_color_was_chosen() {
    let card = CardDefinition::creature(
        OracleId::new("test-chooser"),
        "Test Chooser",
        "{0}",
        &["Wizard"],
        1,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::ChosenColorIs(Color::Red),
        ability: Box::new(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: 3.into(),
            toughness: 0.into(),
        }),
    }));
    let power = |s: &GameState| s.power(s.find_on_battlefield_named(P0, "Test Chooser").unwrap());
    let s = Scenario::new().permanent(P0, card.clone()).build();
    assert_eq!(power(&s), Some(1), "no color was chosen");
    for (n, expected) in [(2, 1), (3, 4)] {
        let s = Scenario::new().build();
        let s = option(&cast_and_resolve(&s, card.clone()), P0, n);
        assert_eq!(power(&s), Some(expected));
    }
}

/// Rules 118.12 / 208.1: "sacrifice it unless you sacrifice any number of
/// creatures with total power 12 or greater": a set with less is refused.
#[test]
fn any_number_with_total_power_at_least() {
    let toll = CardDefinition::sorcery(OracleId::new("test-toll"), "Toll", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature().you_control(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![Together::TotalPowerAtLeast(Amount::Fixed(4))],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, toll)
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let bears: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .collect();
    let toll = s.find_in_hand_named(P0, "Toll").unwrap();
    let s = resolve_top(&cast_from(&s, P0, toll, vec![], Payment::default()).unwrap());
    let pick = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![]).is_err());
    assert!(pick(vec![bears[0]]).is_err());
    let s = pick(bears).unwrap();
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Rules 608.2d / 101.4 / 701.20a: "You and target opponent each secretly
/// choose a creature that player controls. Then those choices are revealed,
/// and that player sacrifices those creatures": the active player chooses
/// first, neither sees the other's choice until both have made it, and both
/// may have chosen the same one.
#[test]
fn creatures_chosen_secretly_are_revealed_together() {
    let card = CardDefinition::sorcery(OracleId::new("test-plot"), "Test Plot", "{0}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::SecretlyChooseObjects {
                players: PlayerRef::EachPlayer,
                filters: vec![
                    ObjectFilter::creature().controlled_by(ControllerFilter::TargetPlayer(0)),
                ],
            }
            .named("chosen"),
            Effect::sacrifice_by(Objects::named("chosen"), PlayerRef::Target(0)),
        ]),
    );
    let begin = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .card_in_hand(P0, card.clone())
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, theirs)
            .build();
        let card = s.find_in_hand_named(P0, "Test Plot").unwrap();
        let cast = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default());
        resolve_top(&cast.unwrap())
    };
    let s = begin(&[GRIZZLY_BEARS, SERRA_ANGEL, SIEGE_WURM]);
    let theirs = [GRIZZLY_BEARS, SERRA_ANGEL, SIEGE_WURM].map(|c| bf(&s, P1, &c));
    assert_eq!(s.pending.as_ref().unwrap().player(), P0);
    assert_prompt_from_catalog("the secret choice", &s);
    let words = mtg_engine::queries::pending_description(&s).unwrap();
    assert_eq!(
        words.detail.as_deref(),
        Some("Your choice stays secret until it's revealed.")
    );
    let own = bf(&s, P0, &BEAR_CUB);
    let pick = |s: &GameState, player, id| {
        let objects = vec![id];
        apply(
            s,
            GameAction::ChooseObjects { player, objects },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&s, P0, own).is_err());
    let s = choose(&s, P0, vec![theirs[1]]);
    assert!(s.log.iter().all(|l| !l.render().contains("Serra Angel")));
    assert!(s.view_for(P1).under_way.is_none(), "it has P0's answer");
    assert_eq!(s.pending.as_ref().unwrap().player(), P1);
    let left = |s: &GameState| theirs.map(|id| s.battlefield.contains(&id));
    let same = choose(&s, P1, vec![theirs[1]]);
    assert_eq!(left(&same), [true, false, true]);
    let s = choose(&s, P1, vec![theirs[0]]);
    assert_eq!(left(&s), [false, false, true]);
    let revealed = |name: &str| {
        let chosen = |l: &mtg_engine::i18n::Message| l.render().contains(name);
        s.log.iter().any(chosen)
    };
    assert!(revealed("Serra Angel") && revealed("Grizzly Bears"));
    // With one creature there's nothing to choose; with none, nothing
    // happens.
    let s = begin(&[SERRA_ANGEL]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(begin(&[]).pending.is_none());
}

/// Rules 101.4 / 608.2e: "each player may discard their hand and draw two
/// cards": each decides in APNAP order, then those who do ("each player who
/// does") discard at once and then draw.
#[test]
fn rule_608_2e_each_player_may_decides_first() {
    let wheel = CardDefinition::sorcery(OracleId::new("test-wheel"), "Test Wheel", "{0}").spell(
        vec![],
        Effect::EachPlayerMay {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachWhoDoes,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachWhoDoes,
                    count: Amount::Fixed(2),
                },
            ])),
        },
    );
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast_and_resolve(&s, wheel);
    let words = queries::pending_description(&s).unwrap();
    assert_eq!(words.text, "Discard your hand, then draw 2 cards");
    let neither = option(&option(&s, P0, 0), P1, 0);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "not discarded yet");
    let both = option(&s, P1, 1);
    let one = option(&s, P1, 0);
    let after = |s: &GameState, p| (s.player(p).hand.len(), s.player(p).graveyard.len());
    // P0's graveyard has the sorcery too.
    assert_eq!((after(&both, P0), after(&both, P1)), ((2, 2), (2, 1)));
    assert_eq!((after(&one, P0), after(&one, P1)), ((2, 2), (1, 0)));
    assert_eq!(after(&neither, P0), (1, 1));
}

/// Rule 608.2d: "for each player, choose friend or foe": the spell's
/// controller chooses for each player as it resolves, in any combination;
/// the friends' part is done before the foes', and the next such spell
/// starts afresh.
#[test]
fn rule_608_2d_friend_or_foe_is_chosen_for_each_player() {
    let lose = |player, n| Effect::LoseLife {
        player,
        amount: Amount::Fixed(n),
    };
    let sanction = CardDefinition::sorcery(OracleId::new("test-sanction"), "Sanction", "{0}")
        .spell(
            vec![],
            Effect::friend_or_foe(lose(PlayerRef::EachFriend, 1), lose(PlayerRef::EachFoe, 5)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, sanction.clone())
        .card_in_hand(P0, sanction)
        .build();
    let cast_it = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Sanction").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let life = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    for (first, second, expected) in [
        (0, 0, (19, 19)),
        (0, 1, (19, 15)),
        (1, 0, (15, 19)),
        (1, 1, (15, 15)),
    ] {
        let asked = cast_it(&s);
        assert_eq!(queries::choice_labels(&asked), ["Friend", "Foe"]);
        let s = option(&asked, P0, first);
        assert_eq!(s.pending.as_ref().unwrap().player(), P0);
        assert_eq!(life(&s), (20, 20), "nothing happens before every choice");
        let s = option(&s, P0, second);
        assert!(s.pending.is_none());
        assert_eq!(life(&s), expected);
    }
    // Yourself friend, then foe: the first spell's choices are forgotten.
    let s = option(&option(&cast_it(&s), P0, 0), P0, 1);
    let s = option(&option(&cast_it(&s), P0, 1), P0, 0);
    assert_eq!(life(&s), (14, 14));
}

/// Rule 608.2d: a player can't choose what's impossible: "you may remove a
/// counter from this creature" isn't offered with too few there, or once
/// the creature has left the battlefield, and what follows "if you do"
/// doesn't happen.
#[test]
fn you_may_remove_a_counter_isnt_offered_without_one() {
    let from_this = |count: Amount| Effect::RemoveCounters {
        from: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count,
    };
    let of_any_kind = Effect::RemoveCountersOfAnyKind {
        from: Objects::This,
        count: Amount::Fixed(1),
    };
    let all = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    let zap = |id: &str| {
        CardDefinition::instant(OracleId::new(id), "Zap", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    // (the cost, counters on the creature, whether it can be paid)
    for (cost, counters, possible) in [
        (from_this(Amount::Fixed(1)), 1, true),
        (from_this(Amount::Fixed(1)), 0, false),
        (from_this(Amount::Fixed(2)), 2, true),
        (from_this(Amount::Fixed(2)), 1, false),
        (from_this(all), 2, true),
        (of_any_kind.clone(), 1, true),
        (of_any_kind, 0, false),
    ] {
        for (dies, as_cost) in [(false, false), (true, false), (false, true), (true, true)] {
            let reward = Effect::gain_life(5);
            let effect = if as_cost {
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Perform {
                        effect: Box::new(cost.clone()),
                        payable: None,
                    },
                    then: Some(Box::new(reward)),
                    otherwise: None,
                }
            } else {
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![cost.clone(), reward])),
                }
            };
            let bear = CardDefinition::creature(
                OracleId::new("test-bear"),
                "Bear",
                "{0}",
                &["Bear"],
                2,
                2,
            )
            .with_ability(Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                effect,
            ));
            let mut s = Scenario::new()
                .permanent(P0, bear)
                .card_in_hand(P0, zap("test-zap"))
                .build();
            let id = s.find_on_battlefield_named(P0, "Bear").unwrap();
            s.objects
                .get_mut(&id)
                .unwrap()
                .counters
                .extend((counters > 0).then_some((CounterKind::PlusOnePlusOne, counters)));
            let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
            let s = if dies {
                let zap = s.find_in_hand_named(P0, "Zap").unwrap();
                let to = vec![Target::Object(id)];
                resolve_top(&cast_from(&s, P0, zap, to, Payment::default()).unwrap())
            } else {
                s
            };
            let s = resolve_top(&s);
            let asked = s.pending.is_some();
            assert_eq!(
                asked,
                possible && !dies,
                "{cost:?} with {counters}, dies: {dies}, as a cost: {as_cost}"
            );
            assert_eq!(s.player(P0).life, 20);
        }
    }
}

/// Rules 608.2d / 701.17b: "you may mill two cards. If you do, ..." isn't
/// offered with one card in the library, however what's milled is named.
#[test]
fn you_may_mill_isnt_offered_with_too_few_cards() {
    let mill = Effect::Mill {
        player: PlayerRef::Controller,
        count: Amount::Fixed(2),
    };
    let card = CardDefinition::sorcery(OracleId::new("test-mill"), "Mill", "{0}").spell(
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                mill.named("milled"),
                Effect::gain_life(5),
            ])),
        },
    );
    for (cards, asked) in [(1, false), (2, true)] {
        let s = Scenario::new().unknown_library(P0, cards).build();
        let s = cast_and_resolve(&s, card.clone());
        assert_eq!(s.pending.is_some(), asked);
        assert_eq!(s.player(P0).life, 20);
    }
}

/// "{0}: Secretly choose a number between 1 and 3 that hasn't been chosen. If
/// you do, an opponent guesses which number you chose, then you reveal the
/// number you chose. If they guessed wrong, they lose life equal to the
/// number they guessed and you gain life equal to yours. If they guessed
/// right, sacrifice this."
fn trap() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-trap"), "Trap", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::guess_a_secret_number(
                (1, 3),
                PlayerRef::EachOpponent,
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::GuessedNumber,
                    },
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::ChosenNumber,
                    },
                ]),
                Effect::sacrifice(Objects::This),
            ),
        ),
    )
}

fn spring_trap(s: &GameState) -> GameState {
    let trap = s.find_on_battlefield_named(P0, "Trap").unwrap();
    resolve_top(&activate(s, P0, trap, 0, vec![], Payment::default()).unwrap())
}

fn numbers_offered(s: &GameState, player: PlayerId) -> Vec<u32> {
    match &s.pending {
        Some(Decision::EffectChoice {
            player: p,
            choice: EffectChoice::NumberAmong { among, .. },
        }) if *p == player => among.clone(),
        other => panic!("a number for {player:?}: {other:?}"),
    }
}

/// Rule 608.2d: a player guesses a number another chose secretly: nothing
/// they're sent (the state, the log, their question) says which it is, and
/// both numbers can be used once it's revealed.
#[test]
fn a_secretly_chosen_number_is_guessed() {
    let s = spring_trap(&Scenario::new().permanent(P0, trap()).build());
    assert_eq!(numbers_offered(&s, P0), [1, 2, 3]);
    assert_prompt_from_catalog("a secret number", &s);
    let chose = |i| option(&s, P0, i);
    let guessing = chose(1);
    assert_eq!(numbers_offered(&guessing, P1), [1, 2, 3]);
    assert_prompt_from_catalog("a guess", &guessing);
    assert_eq!(
        guessing.view_for(P1),
        chose(2).view_for(P1),
        "2 or 3: P1 can't tell"
    );
    assert_ne!(guessing.view_for(P0), chose(2).view_for(P0));

    let wrong = option(&guessing, P1, 2);
    assert!(wrong.pending.is_none());
    assert_eq!((wrong.player(P0).life, wrong.player(P1).life), (22, 17));
    assert!(wrong.find_on_battlefield_named(P0, "Trap").is_some());
    let right = option(&guessing, P1, 1);
    assert_eq!((right.player(P0).life, right.player(P1).life), (20, 20));
    assert!(right.find_on_battlefield_named(P0, "Trap").is_none());
}

/// Rule 607.2d: "a number that hasn't been chosen": each of the permanent's
/// own numbers once; with one left nothing's asked, with none left nothing
/// happens. Another permanent (a new object, 400.7) starts afresh.
#[test]
fn a_number_that_hasnt_been_chosen() {
    let base = Scenario::new().permanent(P0, trap()).build();
    let s = option(&option(&spring_trap(&base), P0, 1), P1, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 19));
    let s = spring_trap(&s);
    assert_eq!(numbers_offered(&s, P0), [1, 3]);
    let s = option(&s, P0, 0);
    assert_eq!(numbers_offered(&s, P1), [1, 3]);
    let s = option(&s, P1, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 16));
    // Only 3 is left: chosen, and guessed.
    let last = spring_trap(&s);
    assert!(last.pending.is_none());
    assert!(last.find_on_battlefield_named(P0, "Trap").is_none());
    // None left.
    let mut s = s;
    let id = s.find_on_battlefield_named(P0, "Trap").unwrap();
    s.object_mut(id).unwrap().numbers_chosen = vec![1, 2, 3];
    let s = spring_trap(&s);
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 16));
    assert!(s.find_on_battlefield_named(P0, "Trap").is_some());
}

/// Rules 608.2d / 101.4: "each player secretly chooses a creature they
/// control and a creature they don't control. Then those choices are
/// revealed": nobody sees anything of the earlier choices, not even that
/// player's own first one to the other, until all are made; a choice of one
/// thing isn't asked; an object chosen twice is there once.
#[test]
fn objects_chosen_secretly_are_revealed_together() {
    let theirs = || Predicate::Controller(ControllerFilter::ThatPlayer);
    let card = CardDefinition::sorcery(OracleId::new("test-secrets"), "Test Secrets", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::SecretlyChooseObjects {
                players: PlayerRef::EachPlayer,
                filters: vec![
                    ObjectFilter::creature().with(theirs()),
                    ObjectFilter::creature().with(!theirs()),
                ],
            }
            .named("chosen"),
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::Aggregate {
                    over: Objects::named("chosen"),
                    what: Aggregate::Count,
                },
            },
            Effect::Destroy(Objects::named("chosen")),
        ]),
    );
    let start = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[LLANOWAR_ELVES, GRAY_OGRE])
        .build();
    let s = cast_and_resolve(&start, card.clone());
    assert_prompt_from_catalog("a secret choice", &s);
    let [bear, lions] = [BEAR_CUB, SAVANNAH_LIONS].map(|c| bf(&s, P0, &c));
    let [elves, ogre] = [LLANOWAR_ELVES, GRAY_OGRE].map(|c| bf(&s, P1, &c));
    let pick = |s: &GameState, player: PlayerId, objects: Vec<ObjectId>| {
        apply(
            s,
            GameAction::ChooseObjects { player, objects },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&s, P0, vec![elves]).is_err(), "one they control");
    assert!(pick(&s, P0, vec![]).is_err());
    assert!(pick(&s, P0, vec![bear, lions]).is_err());
    let s = pick(&s, P0, vec![bear]).unwrap();
    assert!(pick(&s, P0, vec![lions]).is_err(), "one they don't control");
    let one = pick(&s, P0, vec![elves]).unwrap();
    let other = pick(&s, P0, vec![ogre]).unwrap();
    // P1 is asked the same, whatever P0 chose.
    assert_eq!(one.view_for(P1), other.view_for(P1));
    assert_eq!(one.pending, other.pending);
    // P1 chooses the elves too.
    let s = pick(&one, P1, vec![elves]).unwrap();
    assert_eq!(s.view_for(P0).log.len(), 0);
    let s = pick(&s, P1, vec![lions]).unwrap();
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert_eq!(s.permanents().count(), 1);
    assert!(s.find_on_battlefield(P1, &GRAY_OGRE).is_some());

    // With one creature each there's nothing to choose.
    let start = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRAY_OGRE])
        .build();
    let s = cast_and_resolve(&start, card);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents().count(), 0);
    assert_eq!(s.player(P0).life, 18);
}

/// Rules 608.2d / 205.3i / 305.6: "choose a nonbasic land type": any land
/// type but the five basic ones, for the instructions that follow.
#[test]
fn choosing_a_nonbasic_land_type() {
    let march = CardDefinition::sorcery(OracleId::new("test-march"), "Test March", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::ChooseNonbasicLandType,
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_chosen_type: true,
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, march)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.find_in_hand_named(P0, "Test March").unwrap();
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
    assert_prompt_readable("a nonbasic land type", &s);
    let say = |n: &str| {
        let action = GameAction::ChooseName {
            player: P0,
            name: n.to_string(),
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(say("Island").is_err(), "a basic one");
    assert!(say("Goblin").is_err(), "not a land type");
    let c = say("Gate").unwrap().characteristics(forest).unwrap();
    assert!(c.has_subtype("Gate") && c.has_subtype("Forest"));
}
