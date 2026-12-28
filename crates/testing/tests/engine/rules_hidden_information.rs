//! Hidden information (rules 400.2, 401.2, 401.5, 402.3, 406.3, 701.20,
//! 708.5): who may see each object (`GameState::visible_to`) and the game
//! as one player may see it (`GameState::view_for`).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::effect::{CardDestination, CardSource, RestDestination};
use mtg_engine::target::ControllerFilter;
use mtg_engine::*;

fn test_foretell() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-foretell-hidden"),
        "Test Foretell",
        "{3}{R}{R}",
    )
    .spell(vec![], Effect::gain_life(4))
    .with_ability(Ability::foretell("{1}{R}"))
}

/// Rules 400.2 / 401.2 / 402.3: libraries are seen by nobody, a hand by its
/// owner only, the battlefield and graveyards by everyone.
#[test]
fn each_zone_has_its_default_visibility() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BEAR_CUB])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, ISLAND])
        .build();
    let hand = s.player(P0).hand[0];
    let library = s.player(P0).library.clone();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bolt = s.player(P0).graveyard[0];
    assert!(s.visible_to(hand, P0), "402.3: your own hand");
    assert!(!s.visible_to(hand, P1), "402.3: not another player's hand");
    for id in library {
        assert!(!s.visible_to(id, P0) && !s.visible_to(id, P1), "401.2");
    }
    for p in [P0, P1] {
        assert!(s.visible_to(forest, p), "400.2: the battlefield is public");
        assert!(s.visible_to(bolt, p), "400.2: graveyards are public");
    }
}

/// Rule 401.5: "play with the top card of your library revealed" shows the
/// top card, and only it, to every player.
#[test]
fn the_top_card_played_revealed_is_seen_by_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[COURSER_OF_KRUPHIX])
        .library(P0, &[MOUNTAIN, ISLAND])
        .build();
    let library = s.player(P0).library.clone();
    assert!(s.visible_to(library[0], P0) && s.visible_to(library[0], P1));
    assert!(!s.visible_to(library[1], P0) && !s.visible_to(library[1], P1));
}

/// Rules 701.22a / 701.20e: scrying looks at the top card: its controller
/// sees it while the scry is being decided (the decision only shows cards
/// they may see), the opponent doesn't, and once the effect is complete
/// nobody does (701.20a).
#[test]
fn a_card_looked_at_while_scrying_is_seen_by_the_scrying_player_until_the_effect_ends() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &OPT, vec![], Payment::tap(&islands));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { looked },
        ..
    }) = &s.pending
    else {
        panic!("expected the scry decision, got {:?}", s.pending);
    };
    let top = looked[0];
    assert!(
        s.visible_to(top, P0),
        "701.20e: the scrying player looks at it"
    );
    assert!(!s.visible_to(top, P1));
    let view = s.view_for(P1);
    let hidden = view.object(view.player(P0).library[0]).unwrap();
    assert!(hidden.card.unknown, "hidden from P1");
    assert_eq!(hidden.card.name, "Unknown card");
    assert_eq!(
        s.view_for(P0).object(top).unwrap().card.oracle_id,
        Some(MOUNTAIN)
    );
    // Bottom it; the next card is drawn and the effect is over.
    let s = choose(&s, P0, vec![top]);
    assert!(s.pending.is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        bottom, top,
        "on the bottom, the same object (no zone change)"
    );
    assert!(
        !s.visible_to(bottom, P0),
        "701.20a: looked at only while the effect lasted"
    );
}

/// Rule 701.20a: "target opponent reveals their hand" shows it to every
/// player while the spell resolves; afterwards the cards left are hidden
/// again (402.3).
#[test]
fn a_revealed_hand_is_seen_by_everyone_until_the_effect_ends() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[DURESS])
        .hand(P1, &[LIGHTNING_BOLT, BEAR_CUB])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    assert!(!s.visible_to(bear, P0));
    let s = cast(
        &s,
        P0,
        &DURESS,
        vec![Target::Player(P1)],
        Payment::tap(&swamps),
    );
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    assert!(s.visible_to(bolt, P0) && s.visible_to(bear, P0), "revealed");
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.player(P1).graveyard.len() == 1, "Bolt discarded");
    assert!(
        !s.visible_to(bear, P0),
        "701.20a: the reveal ended with the effect"
    );
    assert!(s.visible_to(bear, P1));
}

/// Rules 406.3 / 702.143c: a foretold card is exiled face down; its owner
/// may look at it, nobody else.
#[test]
fn a_foretold_card_is_seen_by_its_owner_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, test_foretell())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Foretell").unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::tap(&mountains),
        },
    );
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(
        s.visible_to(exiled, P0),
        "702.143c: its owner may look at it"
    );
    assert!(!s.visible_to(exiled, P1), "406.3");
    assert!(s.view_for(P1).object(exiled).unwrap().card.unknown);
    assert!(!s.view_for(P0).object(exiled).unwrap().card.unknown);
}

/// Rule 702.143f: at the end of the game, every face-down foretold card is
/// revealed to all players.
#[test]
fn foretold_cards_are_revealed_when_the_game_ends() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, test_foretell())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Foretell").unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::tap(&mountains),
        },
    );
    let exiled = s.exile[0];
    assert!(!s.visible_to(exiled, P1));
    let s = act(&s, GameAction::Concede { player: P1 });
    assert!(s.is_finished());
    assert!(s.visible_to(exiled, P1), "revealed to all players");
}

/// `view_for` hides what the viewer can't see but keeps every zone's size
/// and order, and changes nothing the viewer may see.
#[test]
fn a_players_view_hides_identities_and_keeps_counts() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .hand(P1, &[OPT])
        .library(P0, &[MOUNTAIN, ISLAND, FOREST])
        .library(P1, &[SWAMP, SWAMP])
        .sideboard(P0, &[DURESS])
        .build();
    let view = s.view_for(P1);
    for p in [P0, P1] {
        assert_eq!(
            view.player(p).hand,
            s.player(p).hand,
            "same cards, same order"
        );
        assert_eq!(view.player(p).library.len(), s.player(p).library.len());
        // 401.2: even your own.
        for id in &view.player(p).library {
            let o = view.object(*id).unwrap();
            assert!(o.card.unknown && o.card.oracle_id.is_none(), "hidden");
            assert_eq!(o.zone, Zone::Library(p), "kept in its zone");
            assert!(s.object(*id).is_none(), "701.24a: not its id");
        }
    }
    for id in &s.player(P0).hand {
        let o = view.object(*id).unwrap();
        assert!(o.card.unknown && o.card.oracle_id.is_none(), "hidden");
        assert_eq!(o.zone, Zone::Hand(P0), "kept in its zone");
    }
    let opt = s.player(P1).hand[0];
    assert_eq!(
        view.object(opt),
        s.object(opt),
        "your own hand is untouched"
    );
    for id in &s.battlefield {
        assert_eq!(view.object(*id), s.object(*id), "the battlefield is public");
    }
    assert!(view.player(P0).sideboard[0].unknown, "400.11a: not yours");
    assert_eq!(s.view_for(P0).player(P0).sideboard, s.player(P0).sideboard);
}

/// Rule 708.5: a face-down permanent is seen by its controller only.
#[test]
fn a_face_down_permanent_is_seen_by_its_controller_only() {
    let morph = CardDefinition::creature(
        OracleId::new("test-morph-hidden"),
        "Test Morph",
        "{4}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(Ability::morph("{1}{G}"));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, morph)
        .build();
    let card = s.find_in_hand_named(P0, "Test Morph").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let payment = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::tap(&forests)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], payment).unwrap());
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert!(s.visible_to(id, P0));
    assert!(!s.visible_to(id, P1));
    assert!(s.view_for(P1).object(id).unwrap().card.unknown);
}

/// Rules 406.3 / 701.20e: a card a player looked at and exiled face down
/// stays visible to that player while it remains exiled, to nobody else.
#[test]
fn a_card_looked_at_and_exiled_face_down_stays_visible_to_that_player() {
    let exile = CardDefinition::sorcery(OracleId::new("test-look-exile"), "Test Look", "{G}")
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::EachOpponent,
                    count: 2,
                },
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::ExileFaceDown,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, exile)
        .library(P1, &[BEAR_CUB, MOUNTAIN, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Look").unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&forests)).unwrap());
    let bear = s.player(P1).library[0];
    assert!(
        s.visible_to(bear, P0) && !s.visible_to(bear, P1),
        "P0 looks"
    );
    let s = choose(&s, P0, vec![bear]);
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(s.visible_to(exiled, P0), "406.3: P0 looked at it");
    assert!(!s.visible_to(exiled, P1), "406.3: nobody else");
}

/// Rule 701.20e: "look at target player's hand": shown to the controller
/// only, while the effect is being followed.
#[test]
fn looking_at_a_hand_shows_it_to_the_looker_only() {
    let peek = CardDefinition::sorcery(OracleId::new("test-peek"), "Test Peek", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::LookAt {
                what: Objects::Matching(
                    ObjectFilter::card_in_hand().controlled_by(ControllerFilter::TargetPlayer(0)),
                ),
                player: PlayerRef::Controller,
            },
            // Still resolving: the look lasts until the effect is complete.
            Effect::ChooseCardName(EnterChoiceKind::CardName),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, peek)
        .hand(P1, &[BEAR_CUB, FOREST])
        .build();
    let peek = s.find_in_hand_named(P0, "Test Peek").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, peek)
                .targets(vec![Target::Player(P1)])
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let hand = s.player(P1).hand.clone();
    assert!(
        hand.iter().all(|c| s.visible_to(*c, P0)),
        "the looker sees it"
    );
    assert!(
        !s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("Bear Cub")),
        "not named publicly"
    );
    let s = name(&s, P0, "Forest");
    assert!(
        hand.iter().all(|c| !s.visible_to(*c, P0)),
        "701.20a: until the effect is complete"
    );
}

/// Rule 701.20a (its example under 701.20c, Telepathy): "your opponents
/// play with their hands revealed": every player sees their hands, for as
/// long as the ability applies.
#[test]
fn opponents_play_with_their_hands_revealed() {
    let telepathy =
        CardDefinition::enchantment(OracleId::new("test-telepathy"), "Test Telepathy", "{0}")
            .with_ability(Ability::Static(StaticAbility::ForPlayers {
                players: ControllerFilter::Opponent,
                ability: Box::new(StaticAbility::PlayWithHandRevealed),
            }));
    let s = Scenario::new()
        .permanent(P0, telepathy)
        .hand(P0, &[FOREST])
        .hand(P1, &[BEAR_CUB])
        .build();
    let theirs = s.player(P1).hand[0];
    let mine = s.player(P0).hand[0];
    assert!(s.visible_to(theirs, P0));
    assert!(
        !s.visible_to(mine, P1),
        "the controller's hand stays hidden"
    );
    let view = s.view_for(P0);
    assert_eq!(view.object(theirs).unwrap().card.name, "Bear Cub");
}

// ----- A secret choice (rules 607.2d, 608.2d, 701.20a) -----------------------

/// "When this enchantment enters, secretly choose Human, Merfolk, or
/// Goblin." and "Sacrifice this enchantment, Reveal the creature type you
/// chose: If target creature is the chosen type, you gain 5 life."
fn test_secret() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-secret"), "Test Secret", "{0}")
        .with_ability(
            Ability::when_enters(Effect::choose_creature_type_secretly(&[
                "Human", "Merfolk", "Goblin",
            ]))
            .with_text("When this enchantment enters, secretly choose Human, Merfolk, or Goblin."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis, Cost::RevealChosenCreatureType],
                vec![TargetSpec::creature()],
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().chosen_type(),
                    },
                    Effect::gain_life(5),
                ),
            )
            .with_text("Sacrifice this enchantment, Reveal the creature type you chose: If target creature is the chosen type, you gain 5 life."),
        )
}

fn test_creature(name: &str, ty: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        &[ty],
        1,
        1,
    )
}

/// The secret enchantment entered and P0 chose `ty`.
fn secretly_chosen(ty: &str) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, test_secret())
        .permanent(P1, test_creature("Fishfolk", "Merfolk"))
        .permanent(P1, test_creature("Gobbo", "Goblin"))
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Secret").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CreatureTypeAmong { among, secretly },
            ..
        }) => {
            assert_eq!(among, &["Human", "Merfolk", "Goblin"]);
            assert!(*secretly);
        }
        other => panic!("expected the secret choice, got {other:?}"),
    }
    let elf = apply(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Elf".into(),
        },
        &ApplyFlags::NONE,
    );
    assert!(elf.is_err(), "not one of the three");
    name(&s, P0, ty)
}

/// Rules 608.2d / 607.2d: "secretly choose Human, Merfolk, or Goblin": the
/// choice is one of those, the source's chosen type, seen only by the
/// player who chose it (in the state, in the log).
#[test]
fn a_secretly_chosen_type_is_hidden_from_the_other_players() {
    let s = secretly_chosen("Merfolk");
    let secret = s.find_on_battlefield_named(P0, "Test Secret").unwrap();
    assert_eq!(
        s.object(secret).unwrap().chosen_creature_type.as_deref(),
        Some("Merfolk")
    );
    assert_eq!(s.object(secret).unwrap().chosen_secretly_by, Some(P0));
    assert_eq!(
        s.view_for(P0)
            .object(secret)
            .unwrap()
            .chosen_creature_type
            .as_deref(),
        Some("Merfolk")
    );
    let theirs = s.view_for(P1);
    assert_eq!(theirs.object(secret).unwrap().chosen_creature_type, None);
    // The trigger's logged text names the options, which are public.
    assert!(
        !theirs
            .log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("Merfolk") && !l.contains(" triggers: ")),
        "{:?}",
        theirs.log
    );
}

/// Rule 701.20a: "Reveal the creature type you chose", a cost: the choice
/// is public from then on, and the ability uses it after the source was
/// sacrificed (608.2h, its last known information).
#[test]
fn revealing_a_secret_choice_as_a_cost() {
    let s = secretly_chosen("Merfolk");
    let secret = s.find_on_battlefield_named(P0, "Test Secret").unwrap();
    let merfolk = s.find_on_battlefield_named(P1, "Fishfolk").unwrap();
    let goblin = s.find_on_battlefield_named(P1, "Gobbo").unwrap();
    let i = ability_index(&s, secret, "Reveal the creature type");
    let reveal = |target| {
        activate(
            &s,
            P0,
            secret,
            i,
            vec![Target::Object(target)],
            Payment::default(),
        )
        .unwrap()
    };
    let hit = reveal(merfolk);
    assert!(
        hit.view_for(P1)
            .log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("Merfolk"))
    );
    let lki = hit.last_known_object(secret).unwrap();
    assert_eq!(lki.chosen_secretly_by, None, "revealed");
    assert_eq!(resolve_top(&hit).player(P0).life, 25);
    assert_eq!(resolve_top(&reveal(goblin)).player(P0).life, 20);
}

/// Ruling (A Killer Among Us): only the player who chose the type can
/// reveal it: a player who gained control of the permanent can't pay the
/// cost.
#[test]
fn only_the_player_who_chose_can_reveal_the_choice() {
    let s = secretly_chosen("Goblin");
    let secret = s.find_on_battlefield_named(P0, "Test Secret").unwrap();
    let goblin = s.find_on_battlefield_named(P1, "Gobbo").unwrap();
    let i = ability_index(&s, secret, "Reveal the creature type");
    let s = give_away(&s, P0, secret);
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    let err = activate(
        &s,
        P1,
        secret,
        i,
        vec![Target::Object(goblin)],
        Payment::default(),
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "{err:?}"
    );
}

/// "When this creature enters, secretly choose an opponent." and "Reveal
/// the player you chose: If target creature is controlled by the chosen
/// player, you gain 5 life."
fn test_grudge() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-grudge"), "Test Grudge", "{0}")
        .with_ability(
            Ability::when_enters(Effect::ChooseOpponent { secretly: true })
                .with_text("When this enchantment enters, secretly choose an opponent."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RevealChosenPlayer],
                vec![TargetSpec::creature()],
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature()
                            .controlled_by(ControllerFilter::ChosenPlayer),
                    },
                    Effect::gain_life(5),
                ),
            )
            .with_text("Reveal the player you chose: If target creature is controlled by the chosen player, you gain 5 life."),
        )
}

/// Rules 607.2d / 608.2d / 701.20a: "secretly choose an opponent": only the
/// chooser sees who, until they reveal it as a cost, which only they can
/// pay, once, and only if someone was chosen.
#[test]
fn a_secretly_chosen_opponent_is_hidden_until_revealed() {
    let s = Scenario::new()
        .card_in_hand(P0, test_grudge())
        .permanent(P0, test_creature("Mine", "Goblin"))
        .permanent(P1, test_creature("Theirs", "Goblin"))
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Grudge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let grudge = s.find_on_battlefield_named(P0, "Test Grudge").unwrap();
    let i = ability_index(&s, grudge, "Reveal the player");
    let mine = s.find_on_battlefield_named(P0, "Mine").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    let reveal = |s: &GameState, by, target| {
        activate(
            s,
            by,
            grudge,
            i,
            vec![Target::Object(target)],
            Payment::default(),
        )
    };
    assert!(reveal(&s, P0, theirs).is_err(), "nobody chosen yet");
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "one opponent: nothing to choose");
    let chosen = |view: &GameState| view.object(grudge).unwrap().chosen_player;
    assert_eq!(chosen(&s.view_for(P0)), Some(P1));
    assert_eq!(chosen(&s.view_for(P1)), None);
    let words = |viewer| {
        let view = mtg_engine_core::queries::board_view(&s.view_for(viewer));
        serde_json::to_string(&view).unwrap()
    };
    assert!(words(P0).contains("chosen player: "));
    assert!(words(P1).contains("a player chosen secretly"));

    let shown = reveal(&s, P0, theirs).unwrap();
    assert_eq!(chosen(&shown.view_for(P1)), Some(P1), "revealed");
    assert_eq!(resolve_top(&shown).player(P0).life, 25);
    let other = resolve_top(&reveal(&s, P0, mine).unwrap());
    assert_eq!(other.player(P0).life, 20);
    assert!(reveal(&other, P0, theirs).is_err(), "revealed already");

    let s = act(&give_away(&s, P0, grudge), GameAction::pass(P0));
    let err = reveal(&s, P1, theirs).unwrap_err();
    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "{err:?}"
    );
}

/// Rules 614.12a / 607.2d / 701.20a: "as this creature enters, secretly
/// choose an opponent": chosen by whoever it enters under the control of,
/// before anyone could respond, and hidden until they reveal it. A permanent
/// that became a copy of it later has nobody chosen.
#[test]
fn an_opponent_secretly_chosen_as_it_enters() {
    let grudge = CardDefinition::enchantment(OracleId::new("test-secret"), "Test Secret", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::SecretOpponent))
        .with_ability(
            Ability::activated(
                vec![Cost::RevealChosenPlayer],
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::ChosenPlayer,
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Reveal the player you chose: That player loses 2 life."),
        );
    let s = Scenario::new()
        .card_in_hand(P0, grudge.clone())
        .permanent(P1, grudge)
        .build();
    let card = s.find_in_hand_named(P0, "Test Secret").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none() && s.stack.is_empty());
    let grudge = s.find_on_battlefield_named(P0, "Test Secret").unwrap();
    let placed = s.find_on_battlefield_named(P1, "Test Secret").unwrap();
    let chosen = |view: &GameState, id| view.object(id).unwrap().chosen_player;
    assert_eq!(chosen(&s.view_for(P0), grudge), Some(P1));
    assert_eq!(chosen(&s.view_for(P1), grudge), None);
    assert_eq!(chosen(&s.view_for(P1), placed), Some(P0));
    assert_eq!(chosen(&s.view_for(P0), placed), None);

    let i = ability_index(&s, grudge, "Reveal the player");
    let reveal = |s: &GameState| activate(s, P0, grudge, i, vec![], Payment::default());
    let shown = resolve_top(&reveal(&s).unwrap());
    assert_eq!(chosen(&shown.view_for(P1), grudge), Some(P1));
    assert_eq!(shown.player(P1).life, 18);
    assert!(reveal(&shown).is_err(), "revealed already");
}

/// Whether anything in `view`'s history names the card `oracle`.
fn history_names(view: &GameState, oracle: &OracleId) -> bool {
    let history = serde_json::to_string(&view.history).unwrap();
    let id = serde_json::to_string(oracle).unwrap();
    history.contains(id.trim_matches('"'))
}

/// Casts `card` from P0's hand for free with these targets and resolves it.
fn cast_and_resolve(s: &GameState, card: ObjectId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast_from(s, P0, card, targets, Payment::default()).unwrap())
}

/// Rules 406.3 / 708.2: a permanent exiled face down can't be traced back
/// through the turn's history: the zone change that names the exiled card
/// by its new id doesn't carry the card it was, for any player.
#[test]
fn history_does_not_link_a_face_down_exiled_card_to_what_it_was() {
    let hide = CardDefinition::sorcery(OracleId::new("test-hide-away"), "Test Hide", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ExileFaceDown(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, hide)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Hide").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_resolve(&s, card, vec![Target::Object(bears)]);
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(history_names(&s, &GRIZZLY_BEARS), "the engine keeps it");
    for p in [P0, P1] {
        assert!(
            !history_names(&s.view_for(p), &GRIZZLY_BEARS),
            "406.3: nobody may trace the face-down card"
        );
        assert!(
            s.view_for(p)
                .last_known
                .get(&exiled)
                .is_none_or(|o| o.card.unknown),
            "nor through its last known information"
        );
    }
}

/// Rules 401.2 / 701.24a: a card shuffled into a library can't be found
/// again through the zone change that put it there.
#[test]
fn history_does_not_locate_a_card_shuffled_into_a_library() {
    let tuck = CardDefinition::sorcery(OracleId::new("test-tuck"), "Test Tuck", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: mtg_engine::effect::LibraryPosition::Shuffled,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, tuck)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Tuck").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_resolve(&s, card, vec![Target::Object(bears)]);
    assert_eq!(s.player(P1).library.len(), 4);
    assert!(history_names(&s, &GRIZZLY_BEARS), "the engine keeps it");
    for p in [P0, P1] {
        assert!(!history_names(&s.view_for(p), &GRIZZLY_BEARS), "401.2");
    }
}

/// Rules 401.2 / 400.7: nor is it told that the card drawn, played or put away
/// from there is the one that was put there, until it's seen again.
#[test]
fn history_does_not_tell_that_a_card_put_into_a_library_was_drawn() {
    let tuck = CardDefinition::sorcery(OracleId::new("test-tuck-own"), "Test Tuck", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: mtg_engine::effect::LibraryPosition::Shuffled,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, tuck)
        .card_in_hand(
            P0,
            free_sorcery("test-draw-it", "Test Draw", Effect::draw(1)),
        )
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Tuck").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_resolve(&s, card, vec![Target::Object(bears)]);
    assert!(!history_names(&s.view_for(P1), &GRIZZLY_BEARS), "401.2");
    let s = cast_named(&s, "Test Draw");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(history_names(&s.view_for(P0), &GRIZZLY_BEARS), "their own");
    assert!(!history_names(&s.view_for(P1), &GRIZZLY_BEARS), "drawn");
    let cast = GameAction::cast(P0, bears).build();
    let cast = mtg_engine::queries::auto_payment(&s, &cast).unwrap();
    let s = apply(&s, cast, &ApplyFlags::default()).unwrap();
    assert!(history_names(&s.view_for(P1), &GRIZZLY_BEARS), "now seen");
}

/// Rules 701.58a / 708.2: a cloaked card's identity isn't in the history
/// its opponent sees.
#[test]
fn history_does_not_reveal_a_cloaked_card() {
    let cloak = CardDefinition::sorcery(OracleId::new("test-cloak-hidden"), "Test Cloak", "{0}")
        .spell(vec![], Effect::cloak_top(1));
    let s = Scenario::new()
        .card_in_hand(P0, cloak)
        .library(P0, &[GRIZZLY_BEARS, MOUNTAIN])
        .build();
    let card = s.find_in_hand_named(P0, "Test Cloak").unwrap();
    let s = cast_and_resolve(&s, card, vec![]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert!(!history_names(&s.view_for(P1), &GRIZZLY_BEARS), "708.2");
}

// ----- Knowing library cards (`GameState::knows`) ---------------------------

/// A sorcery with no cost doing `effect`, for the knowledge tests.
fn free_sorcery(id: &'static str, name: &'static str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(id), name, "{0}").spell(vec![], effect)
}

/// Casts the free card named `name` from P0's hand and resolves it.
fn cast_named(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    cast_and_resolve(s, card, vec![])
}

/// Whether `player`'s view shows `id`'s face.
fn shown(s: &GameState, id: ObjectId, player: PlayerId) -> bool {
    // An unknown library card has another number in the view.
    let view = s.view_for(player);
    view.object(id).is_some_and(|o| !o.card.unknown)
}

/// The library card `card` of `player`'s library.
fn lib(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    find_in_library(s, player, card).unwrap()
}

/// Rules 701.22a / 701.20e / 401.2: after a scry the scrying player still
/// knows the cards they looked at, in the order they left them (on top and
/// on the bottom), though the look itself is over (701.20a): rules
/// visibility is unchanged, only `knows` and the player's view show them.
/// The opponent knows nothing.
#[test]
fn a_scrying_player_keeps_knowing_the_cards_they_scried() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            free_sorcery("test-scry-2", "Test Scry", Effect::scry(2)),
        )
        .library(P0, &[MOUNTAIN, ISLAND, FOREST, SWAMP])
        .build();
    let s = cast_named(&s, "Test Scry");
    let island = lib(&s, P0, &ISLAND);
    let s = choose(&s, P0, vec![island]);
    assert!(s.pending.is_none());
    let library = s.player(P0).library.clone();
    let mountain = lib(&s, P0, &MOUNTAIN);
    assert_eq!(library[0], mountain, "kept on top");
    assert_eq!(library[3], island, "on the bottom");
    for id in [mountain, island] {
        assert!(
            s.knows(id, P0) && shown(&s, id, P0),
            "the scrying player knows it"
        );
        assert!(!s.visible_to(id, P0), "701.20a: the look itself is over");
        assert!(
            !s.knows(id, P1) && !shown(&s, id, P1),
            "401.2: not the opponent"
        );
    }
    for card in [FOREST, SWAMP] {
        let id = lib(&s, P0, &card);
        assert!(!s.knows(id, P0) && !shown(&s, id, P0), "never looked at");
    }
}

/// Rule 701.25a: the cards a surveilling player kept on top stay known to
/// them; the one put into the graveyard is public anyway.
#[test]
fn a_surveilling_player_keeps_knowing_the_cards_they_kept() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            free_sorcery("test-surveil-2", "Test Surveil", Effect::surveil(2)),
        )
        .library(P0, &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let s = cast_named(&s, "Test Surveil");
    let mountain = lib(&s, P0, &MOUNTAIN);
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.pending.is_none());
    let island = lib(&s, P0, &ISLAND);
    assert_eq!(s.player(P0).library[0], island);
    assert!(s.knows(island, P0) && shown(&s, island, P0));
    assert!(!shown(&s, island, P1));
    assert!(!shown(&s, lib(&s, P0, &FOREST), P0));
}

/// Rules 701.23a / 701.24a / 608.2c: "search your library for a card, then
/// shuffle and put that card on top": the searcher knows the card on top;
/// the shuffled cards under it are unknown again, and the opponent sees
/// nothing.
#[test]
fn a_card_tutored_to_the_top_is_known_to_the_searcher() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[VAMPIRIC_TUTOR])
        .library(P0, &[MOUNTAIN, ISLAND, FOREST, PLAINS])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(&s, P0, &VAMPIRIC_TUTOR, vec![], Payment::tap(&swamps));
    let s = resolve_top(&s);
    let forest = lib(&s, P0, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.pending.is_none());
    let forest = lib(&s, P0, &FOREST);
    assert_eq!(s.player(P0).library[0], forest, "on top");
    assert!(s.knows(forest, P0) && shown(&s, forest, P0));
    assert!(!shown(&s, forest, P1), "the opponent doesn't know it");
    for id in &s.player(P0).library[1..] {
        assert!(!shown(&s, *id, P0), "701.24a: the rest was shuffled");
    }
}

/// Rule 701.20a: a library card revealed to every player, which stays
/// where it is, is known to every player once the reveal is over.
#[test]
fn a_library_card_revealed_to_everyone_stays_known_to_everyone() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            free_sorcery(
                "test-reveal-top",
                "Test Reveal",
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            ),
        )
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let s = cast_named(&s, "Test Reveal");
    assert!(s.pending.is_none());
    let top = s.player(P0).library[0];
    for p in [P0, P1] {
        assert!(!s.visible_to(top, p), "701.20a: the reveal is over");
        assert!(s.knows(top, p) && shown(&s, top, p), "everyone saw it");
    }
    assert!(!shown(&s, s.player(P0).library[1], P0));
}

/// Rules 701.20e / 401.4: "look at the top N cards of your library, then
/// put them back in any order": the player sees them while ordering, and
/// knows them afterwards in the order they chose; the card under them
/// stays unknown.
#[test]
fn cards_looked_at_and_put_back_in_any_order_are_known_in_that_order() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[INDEX])
        .library(
            P0,
            &[MOUNTAIN, ISLAND, FOREST, SWAMP, PLAINS, GRIZZLY_BEARS],
        )
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &INDEX, vec![], Payment::tap(&islands));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the order decision, got {:?}", s.pending);
    };
    let cards = cards.clone();
    for id in &cards {
        assert!(s.visible_to(*id, P0), "701.20e: they look at them");
        assert!(!s.visible_to(*id, P1));
    }
    let mut order = cards.clone();
    order.reverse();
    let s = choose(&s, P0, order.clone());
    assert!(s.pending.is_none());
    assert_eq!(&s.player(P0).library[..5], &order[..]);
    for id in &order {
        assert!(shown(&s, *id, P0) && !shown(&s, *id, P1));
    }
    let bears = lib(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).library[5], bears);
    assert!(!shown(&s, bears, P0), "not looked at");
}

/// Rules 401.4 / 402.3: cards put from a hand on top of a library are known
/// to the player who saw them in hand, not to their opponent (Brainstorm).
#[test]
fn cards_put_back_from_hand_are_known_to_their_owner() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[BRAINSTORM, BEAR_CUB, LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN, ISLAND, FOREST, SWAMP])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &BRAINSTORM, vec![], Payment::tap(&islands));
    let s = resolve_top(&s);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![cub, bolt]);
    // Rule 401.4: in any order.
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bolt, cub])
    } else {
        s
    };
    assert!(s.pending.is_none());
    let library = s.player(P0).library.clone();
    let bolt = lib(&s, P0, &LIGHTNING_BOLT);
    let cub = lib(&s, P0, &BEAR_CUB);
    assert_eq!(&library[..2], &[bolt, cub], "the order chosen");
    for id in [bolt, cub] {
        assert!(s.knows(id, P0) && shown(&s, id, P0));
        assert!(!s.knows(id, P1) && !shown(&s, id, P1), "402.3: never seen");
    }
    assert!(!shown(&s, library[2], P0), "the card under them");
}

/// Rule 400.2: a permanent put on top of its owner's library from the
/// battlefield was public, so every player knows it there.
#[test]
fn a_permanent_put_on_top_is_known_to_everyone() {
    let tuck = CardDefinition::sorcery(OracleId::new("test-tuck-top"), "Test Tuck", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: mtg_engine::effect::LibraryPosition::Top,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, tuck)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[MOUNTAIN, ISLAND])
        .build();
    let card = s.find_in_hand_named(P0, "Test Tuck").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_resolve(&s, card, vec![Target::Object(bears)]);
    let top = s.player(P1).library[0];
    assert_eq!(top, lib(&s, P1, &GRIZZLY_BEARS));
    for p in [P0, P1] {
        assert!(s.knows(top, p) && shown(&s, top, p));
        assert!(!s.visible_to(top, p), "401.2: nobody may look at it");
    }
}

/// Rule 401.4: several cards put into a library at once are arranged by
/// their owner, who doesn't reveal the order: the other players, who saw
/// the permanents, don't know which is where.
#[test]
fn the_order_of_several_cards_put_back_together_is_known_to_their_owner_only() {
    let tuck = free_sorcery(
        "test-tuck-all",
        "Test Tuck All",
        Effect::PutIntoLibrary {
            what: Objects::Matching(ObjectFilter::creature()),
            position: mtg_engine::effect::LibraryPosition::Top,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, tuck)
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .library(P1, &[MOUNTAIN])
        .build();
    let s = cast_named(&s, "Test Tuck All");
    let s = if s.pending.is_some() {
        let cards = s.player(P1).library.clone();
        panic!("unexpected decision {:?} ({cards:?})", s.pending);
    } else {
        s
    };
    for id in &s.player(P1).library[..2] {
        assert!(shown(&s, *id, P1), "the owner arranged them");
        assert!(!shown(&s, *id, P0), "401.4: the order isn't revealed");
    }
}

/// Rule 401.4: cards put on the bottom in a random order aren't known
/// there by anyone, even the player who looked at them.
#[test]
fn cards_put_on_the_bottom_in_a_random_order_are_not_known() {
    let dig = free_sorcery(
        "test-dig-random",
        "Test Dig",
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, dig)
        .library(P0, &[MOUNTAIN, ISLAND, FOREST, SWAMP])
        .build();
    let s = cast_named(&s, "Test Dig");
    let mountain = lib(&s, P0, &MOUNTAIN);
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.pending.is_none());
    for id in &s.player(P0).library {
        assert!(!s.knows(*id, P0) && !shown(&s, *id, P0));
    }
}

/// Rules 701.24a / 701.20d: shuffling a library ends what anyone knew of
/// its cards.
#[test]
fn a_shuffle_ends_knowing_library_cards() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            free_sorcery("test-scry-2b", "Test Scry", Effect::scry(2)),
        )
        .card_in_hand(
            P0,
            free_sorcery(
                "test-shuffle",
                "Test Shuffle",
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ),
        )
        .library(P0, &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let s = cast_named(&s, "Test Scry");
    let s = keep_all(&s);
    let top = s.player(P0).library[0];
    assert!(s.knows(top, P0));
    let s = cast_named(&s, "Test Shuffle");
    for id in &s.player(P0).library {
        assert!(!s.knows(*id, P0) && !shown(&s, *id, P0));
    }
}

/// Rule 400.7: a known card that's drawn is a new object; the cards under
/// it stay known, in their (new) positions.
#[test]
fn drawing_a_known_card_keeps_the_rest_known() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            free_sorcery("test-scry-2c", "Test Scry", Effect::scry(2)),
        )
        .card_in_hand(
            P0,
            free_sorcery("test-draw-1", "Test Draw", Effect::draw(1)),
        )
        .library(P0, &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let s = cast_named(&s, "Test Scry");
    let s = keep_all(&s);
    let island = lib(&s, P0, &ISLAND);
    let s = cast_named(&s, "Test Draw");
    let drawn = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    assert!(
        s.object(drawn).unwrap().known_to.is_empty(),
        "400.7: a new object"
    );
    assert_eq!(s.player(P0).library[0], island);
    assert!(s.knows(island, P0) && shown(&s, island, P0));
    assert!(!shown(&s, island, P1));
    assert!(!shown(&s, lib(&s, P0, &FOREST), P0));
}

/// Rule 401.2 (and its exception, 401.5): "you may look at the top card of
/// target opponent's library any time" (`StaticAbility::MayLookAt`) shows
/// that card, and only it, to the ability's controller, not to its owner.
#[test]
fn a_player_may_look_at_the_top_card_of_another_players_library() {
    let spyglass = CardDefinition::artifact(OracleId::new("test-spyglass"), "Spyglass", "{1}")
        .with_ability(Ability::Static(StaticAbility::MayLookAt(
            ObjectFilter::card_in_library()
                .owned_by(ControllerFilter::Opponent)
                .top_of_library(),
        )));
    let s = Scenario::new()
        .permanent(P0, spyglass)
        .library(P0, &[ISLAND])
        .library(P1, &[MOUNTAIN, FOREST])
        .build();
    let theirs = s.player(P1).library.clone();
    let mine = s.player(P0).library[0];
    assert!(s.visible_to(theirs[0], P0), "their top card");
    assert!(!s.visible_to(theirs[1], P0), "401.2: only the top card");
    assert!(!s.visible_to(theirs[0], P1), "not to its owner");
    assert!(!s.visible_to(mine, P0), "not your own library");
}

/// Rule 406.3 (Induced Amnesia's ruling, "no player may look at the exiled
/// cards"): a player's hand exiled face down is looked at by nobody, its
/// owner included: seeing one's own hand isn't an instruction to look at
/// the cards (unlike a card looked at and then exiled face down).
#[test]
fn rule_406_3_a_hand_exiled_face_down_is_seen_by_nobody() {
    let amnesia = CardDefinition::sorcery(OracleId::new("test-amnesia"), "Test Amnesia", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::ExileFaceDownWithSource(Objects::Matching(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        );
    for victim in [P1, P0] {
        let s = Scenario::new()
            .card_in_hand(P0, amnesia.clone())
            .hand(victim, &[BEAR_CUB])
            .build();
        let card = s.find_in_hand_named(P0, "Test Amnesia").unwrap();
        let s = cast_and_resolve(&s, card, vec![Target::Player(victim)]);
        let exiled = s.exile[0];
        assert!(s.object(exiled).unwrap().face_down);
        assert!(
            !s.visible_to(exiled, P0) && !s.visible_to(exiled, P1),
            "406.3: nobody, {victim:?}'s hand"
        );
    }
}

/// Rules 406.3 / 406.3a: a static ability letting a player look at cards
/// exiled face down ("you may look at cards exiled with this", Jester's
/// Scepter; `StaticAbility::MayLookAt`) shows them to that player only.
#[test]
fn rule_406_3a_a_player_may_look_at_cards_exiled_face_down() {
    let amnesia = CardDefinition::sorcery(OracleId::new("test-amnesia"), "Test Amnesia", "{0}")
        .spell(
            vec![TargetSpec::player()],
            Effect::ExileFaceDownWithSource(Objects::Matching(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        );
    let lens = CardDefinition::artifact(OracleId::new("test-lens"), "Lens", "{1}").with_ability(
        Ability::Static(StaticAbility::MayLookAt(ObjectFilter::card_in_exile())),
    );
    let s = Scenario::new()
        .permanent(P0, lens)
        .card_in_hand(P0, amnesia)
        .hand(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Amnesia").unwrap();
    let s = cast_and_resolve(&s, card, vec![Target::Player(P1)]);
    let exiled = s.exile[0];
    assert!(s.object(exiled).unwrap().face_down);
    assert!(s.visible_to(exiled, P0), "the lens's controller");
    assert!(!s.visible_to(exiled, P1), "not its owner");
    // Rule 406.3: they may keep looking once the lens is gone.
    let s = Scenario::new()
        .hand(P0, &[NATURALIZE])
        .mana(P0, ManaType::Green, 2)
        .add_to(&s);
    let lens = s.permanents().find(|o| o.card.name == "Lens").unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(lens)],
        Payment::from_pool(),
    ));
    assert!(s.object(lens).is_none());
    assert!(s.visible_to(exiled, P0) && !s.visible_to(exiled, P1));
}

/// Rule 613.10: "each player may look at [those cards]" (Shared Fate) lets
/// each of them, judged for each: here the cards their opponent owned.
#[test]
fn each_player_may_look_at_cards_exiled_face_down() {
    let fate = CardDefinition::enchantment(OracleId::new("test-fate"), "Fate", "{4}{U}")
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                of: PlayerRef::EachPlayer,
                count: Box::new(Amount::Fixed(1)),
            }),
        ))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::MayLookAt(
                ObjectFilter::card_in_exile()
                    .exiled_with_source()
                    .opponent_controls(),
            )),
        }));
    let s = Scenario::new()
        .card_in_hand(P0, fate)
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .build();
    let fate = s.find_in_hand_named(P0, "Fate").unwrap();
    let s = resolve_top(&cast_from(&s, P0, fate, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
    for &id in &s.exile {
        let owner = s.object(id).unwrap().owner;
        assert!(!s.visible_to(id, owner), "not its owner");
        assert!(s.visible_to(id, s.opponents(owner)[0]));
    }
}

/// "Each player chooses a card in their hand. Then each player reveals
/// their chosen card. The owner of each creature card revealed this way
/// with the lowest mana value puts it onto the battlefield."
fn gambit() -> CardDefinition {
    let revealed = || {
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .among(Objects::named("revealed"))
    };
    CardDefinition::sorcery(OracleId::new("test-gambit"), "Test Gambit", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
            Effect::PutOntoBattlefield {
                what: Objects::Matching(revealed().max_mana_value_amount(Amount::Aggregate {
                    over: Objects::Matching(revealed()),
                    what: Aggregate::LeastManaValue,
                })),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    )
}

/// Rule 101.4a: a card a player chooses from their hand while others are
/// still to choose stays face down: another player's view says neither
/// which card it is nor which of their cards, though they've seen that hand
/// before. Then the cards are revealed, and of the creature cards (rule
/// 202.3) those with the lowest mana value enter, tied ones too.
#[test]
fn rule_101_4a_cards_chosen_in_hands_stay_hidden_until_revealed() {
    let play = |theirs: &OracleId| {
        let s = Scenario::new()
            .card_in_hand(P0, gambit())
            .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
            .hand(P1, &[MOUNTAIN, theirs.clone()])
            .build();
        let card = s.find_in_hand_named(P0, "Test Gambit").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
        let s = choose(&s, P0, vec![bears]);
        let chosen = |s: &GameState| {
            s.paused_resolution
                .as_ref()
                .unwrap()
                .ctx
                .last_chosen
                .clone()
        };
        assert_eq!(chosen(&s.view_for(P0)), [bears]);
        assert!(chosen(&s.view_for(P1)).is_empty());
        assert!(!s.visible_to(bears, P1));
        let card = s.find_in_hand(P1, theirs).unwrap();
        let s = choose(&s, P1, vec![card]);
        assert!(s.pending.is_none() && s.paused_resolution.is_none());
        s
    };
    let s = play(&CRAW_WURM);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &CRAW_WURM).is_some(), "not the lowest");
    let s = play(&GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = play(&LIGHTNING_BOLT);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
}

/// The log as `player` reads it.
fn read(s: &GameState, player: PlayerId) -> Vec<String> {
    queries::log_text(&s.view_for(player))
}

/// Whether what `player` is sent names `card` anywhere.
fn sent(s: &GameState, player: PlayerId, card: &str) -> bool {
    serde_json::to_string(&s.view_for(player))
        .unwrap()
        .contains(card)
}

/// Rules 400.2 / 402.3: a card another player draws is "a card" in the log
/// they're sent, without the ids that would tell which one it was.
#[test]
fn the_log_names_a_drawn_card_to_its_owner_only() {
    let s = Scenario::new()
        .card_in_hand(P0, free_sorcery("test-draw", "Test Draw", Effect::draw(1)))
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let s = cast_named(&s, "Test Draw");
    let (own, other) = (read(&s, P0), read(&s, P1));
    assert!(
        own.iter()
            .any(|l| l.starts_with("Lightning Bolt moves from Player 1's library")),
        "{own:?}"
    );
    assert!(
        other.contains(&"a card moves from Player 1's library to Player 1's hand".to_string()),
        "{other:?}"
    );
    assert!(!sent(&s, P1, "Lightning Bolt"));
}

/// Rule 701.9a: a discarded card is named to everyone, the entry made while
/// it was still in the hand included; the one drawn before stays unnamed.
#[test]
fn the_log_names_a_discarded_card_to_everyone() {
    let s = Scenario::new()
        .card_in_hand(P0, does_loot())
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = cast_named(&s, "Test Loot");
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let other = read(&s, P1);
    assert!(
        other.contains(&"Player 1 discards Bear Cub".to_string()),
        "{other:?}"
    );
    assert!(!sent(&s, P1, "Lightning Bolt"));
}

fn does_loot() -> CardDefinition {
    free_sorcery(
        "test-loot",
        "Test Loot",
        Effect::Sequence(vec![
            Effect::draw(1),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(1.into()),
            },
        ]),
    )
}

/// Rules 702.143a / 406.3: a foretold card is named to its owner only.
#[test]
fn the_log_names_a_foretold_card_to_its_owner_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND])
        .card_in_hand(P0, test_foretell())
        .build();
    let card = s.player(P0).hand[0];
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::tap(&lands),
        },
    );
    assert!(read(&s, P0).iter().any(|l| l.contains("Test Foretell")));
    assert!(!sent(&s, P1, "Test Foretell"));
}

/// The generator's state would tell every shuffle, coin and die to come
/// (701.24a).
#[test]
fn a_view_does_not_hold_the_random_generator() {
    let build = |seed| {
        Scenario::new()
            .library(P0, &[MOUNTAIN, ISLAND])
            .seed(seed)
            .build()
    };
    assert_ne!(build(1).rng, build(2).rng);
    for p in [P0, P1] {
        assert_eq!(build(1).view_for(p).rng, build(2).view_for(p).rng);
    }
}

/// Rule 701.24a: a card known before a shuffle can't be found again by its
/// id, in the library or as it's drawn.
#[test]
fn a_card_cant_be_followed_through_a_shuffle() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            free_sorcery("test-scry-3", "Test Scry", Effect::scry(3)),
        )
        .card_in_hand(
            P0,
            free_sorcery(
                "test-shuffle-draw",
                "Test Shuffle",
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ),
        )
        .library(P0, &[MOUNTAIN, ISLAND, FOREST])
        .build();
    let s = keep_all(&cast_named(&s, "Test Scry"));
    let seen = s.player(P0).library.clone();
    assert_eq!(
        s.view_for(P0).player(P0).library,
        seen,
        "known in their places"
    );
    let s = cast_named(&s, "Test Shuffle");
    for p in [P0, P1] {
        let view = s.view_for(p);
        assert_eq!(view.player(P0).library.len(), 3);
        for id in &seen {
            assert!(!view.player(P0).library.contains(id));
            assert!(view.object(*id).is_none());
        }
        for id in &view.player(P0).library {
            assert!(view.object(*id).unwrap().card.unknown);
        }
    }
}

/// Rule 701.23a: a player searches their library alone: the other is told
/// neither which cards they may find nor how many.
#[test]
fn a_search_does_not_tell_the_other_player_what_can_be_found() {
    let search = free_sorcery(
        "test-search",
        "Test Search",
        Effect::search_library(
            ObjectFilter::card_in_library().any_type(&[CardType::Creature]),
            1,
            CardDestination::Hand,
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, search)
        .library(P0, &[MOUNTAIN, BEAR_CUB, BEAR_CUB])
        .build();
    let s = cast_named(&s, "Test Search");
    let from = |viewer| match queries::request_for(&s, Some(viewer)).unwrap().asked {
        queries::Asked::Objects { from, .. } => from,
        other => panic!("{other:?}"),
    };
    assert_eq!(from(P0).len(), 2);
    assert!(from(P1).is_empty());
    assert!(!sent(&s, P1, "Bear Cub"));
    for id in from(P0) {
        assert!(s.view_for(P0).object(id).is_some_and(|o| !o.card.unknown));
    }
}

/// Rule 406.3: cards exiled face down unseen and then shuffled into a library:
/// how they last existed in exile stays hidden from everyone, their
/// controller too. One who looked at them as they were exiled still sees
/// what they saw.
#[test]
fn how_a_face_down_exiled_card_last_existed_stays_hidden() {
    let back = |exiled: Effect| {
        let there_and_back = free_sorcery(
            "test-there-and-back",
            "There and Back",
            Effect::seq(vec![
                exiled.named("hidden"),
                Effect::PutIntoLibrary {
                    what: Objects::named("hidden"),
                    position: mtg_engine::effect::LibraryPosition::Shuffled,
                },
            ]),
        );
        let s = Scenario::new()
            .card_in_hand(P0, there_and_back)
            .library(P0, &[GRIZZLY_BEARS, MOUNTAIN, ISLAND])
            .build();
        cast_named(&s, "There and Back")
    };
    let known = |s: &GameState, p: PlayerId| {
        let view = s.view_for(p);
        view.last_known
            .unnoted()
            .values()
            .filter(|o| o.zone == Zone::Exile)
            .map(|o| !o.card.unknown)
            .collect::<Vec<_>>()
    };
    let s = back(Effect::ExileFaceDown(Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(2)),
    }));
    assert_eq!(s.player(P0).library.len(), 3);
    for p in [P0, P1] {
        assert_eq!(known(&s, p), [false, false], "{p:?}");
    }
    let s = back(Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(1),
        filter: ObjectFilter::in_zone(FilterZone::Any),
        min: 1,
        max: 1,
        destination: CardDestination::ExileFaceDown,
        rest: RestDestination::Stay,
        together: vec![],
    });
    let s = match &s.pending {
        Some(_) => choose(&s, P0, vec![s.player(P0).library[0]]),
        None => s,
    };
    assert_eq!(known(&s, P0), [true], "they looked at it");
    assert_eq!(known(&s, P1), [false]);
}
