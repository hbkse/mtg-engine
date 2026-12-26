//! Searching (rule 701.23): several zones searched together, "search [A]
//! and/or [B]" (a choice of zones, only a library searched is shuffled),
//! one search for several described cards (701.23h), an opponent choosing
//! among the found cards, "whenever a player searches their library" (the
//! search as an event), and searching the library and outside the game
//! together (400.11b).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::effect::{CardDestination, CardSource, RestDestination};
use mtg_engine::*;

fn creature_card() -> ObjectFilter {
    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)
}

fn sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(targets, effect)
}

fn cast_named(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    cast_from(s, P0, card, targets, Payment::from_pool()).unwrap()
}

fn shuffled(s: &GameState, player: PlayerId) -> bool {
    s.history
        .this_turn
        .iter()
        .any(|e| matches!(e, GameEvent::Shuffled { player: p, .. } if *p == player))
}

fn searched(s: &GameState) -> Vec<(PlayerId, PlayerId)> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::Searched { player, owner } => Some((*player, *owner)),
            _ => None,
        })
        .collect()
}

fn candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// "Search your library and/or graveyard for a creature card and put it
/// onto the battlefield. If you search your library this way, shuffle."
fn quest() -> CardDefinition {
    sorcery(
        "Test Quest",
        vec![],
        Effect::search_and_or(vec![CardSource::Library, CardSource::Graveyard], |from| {
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from,
                filter: creature_card(),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }
        }),
    )
}

fn quest_position() -> GameState {
    Scenario::new()
        .card_in_hand(P0, quest())
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND])
        .graveyard(P0, &[BEAR_CUB])
        .build()
}

/// Rules 608.2d / 701.23a: "and/or" is a choice of the zones searched;
/// searching only the graveyard doesn't search (or shuffle) the library.
#[test]
fn search_and_or_the_graveyard_only() {
    let s = resolve_top(&cast_named(&quest_position(), "Test Quest", vec![]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChoiceOf { options },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice of zones, got {:?}", s.pending);
    };
    assert_eq!(options.len(), 3, "library, graveyard, or both");
    let s = option(&s, P0, 1);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert_eq!(candidates(&s), vec![bear]);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(!shuffled(&s, P0), "the library wasn't searched");
    assert!(searched(&s).is_empty());
}

/// Both zones searched together: a card from either may be found, and the
/// library searched is shuffled.
#[test]
fn search_and_or_both_zones() {
    let s = resolve_top(&cast_named(&quest_position(), "Test Quest", vec![]));
    let s = option(&s, P0, 2);
    let lions = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Savannah Lions")
        .unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let found = candidates(&s);
    assert!(found.contains(&lions) && found.contains(&bear));
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(shuffled(&s, P0));
    assert_eq!(searched(&s), vec![(P0, P0)]);
}

/// Rule 701.23a: "search target opponent's graveyard, hand, and library for
/// up to four cards with that name and exile them. Then that player
/// shuffles."
#[test]
fn search_several_zones_of_another_player() {
    let purge = sorcery(
        "Test Purge",
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Several(vec![
                CardSource::GraveyardOf(PlayerRef::Target(0)),
                CardSource::HandOf(PlayerRef::Target(0)),
                CardSource::LibraryOf(PlayerRef::Target(0)),
            ]),
            filter: ObjectFilter::in_zone(FilterZone::Any).named("Bear Cub"),
            min: 0,
            max: 4,
            destination: CardDestination::Exile,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, purge)
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .hand(P1, &[BEAR_CUB, ISLAND])
        .library(P1, &[FOREST, BEAR_CUB])
        .library(P0, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Purge", vec![Target::Player(P1)]));
    let found = candidates(&s);
    assert_eq!(found.len(), 3, "one from each of the opponent's zones");
    let s = choose(&s, P0, found);
    let exiled = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Bear Cub")
        .count();
    assert_eq!(exiled, 3);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(shuffled(&s, P1) && !shuffled(&s, P0));
    assert_eq!(searched(&s), vec![(P0, P1)]);
}

/// Rule 701.23h: "search your library for a basic land card and a creature
/// card" is one search; each card found is a different one of those.
#[test]
fn one_search_for_several_described_cards() {
    let s = Scenario::new()
        .card_in_hand(
            P0,
            sorcery(
                "Test Journey",
                vec![],
                Effect::search_library_for_each(
                    vec![
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Land)
                            .supertype(Supertype::Basic),
                        creature_card(),
                    ],
                    CardDestination::Hand,
                ),
            ),
        )
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Journey", vec![]));
    let lib = s.player(P0).library.clone();
    let (forest, island, bear, lions) = (lib[0], lib[1], lib[2], lib[3]);
    assert_eq!(candidates(&s).len(), 4);
    let two_lands = act_result(&s, vec![forest, island]);
    assert!(
        two_lands.is_err(),
        "two basic lands aren't a land and a creature"
    );
    assert!(act_result(&s, vec![bear, lions]).is_err());
    let s = choose(&s, P0, vec![forest, bear]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(searched(&s).len(), 1, "a single search");
    assert!(shuffled(&s, P0));
}

/// Rule 701.23h: `Effect::Search` itself takes several descriptions ("a
/// black card, a green card, and a blue card"): each card found matches a
/// different one, so a card of two of the colours fills only one of them.
#[test]
fn a_search_with_several_descriptions_fills_each_once() {
    let of = |c: Color| ObjectFilter::card_in_library().color(c);
    let s = Scenario::new()
        .card_in_hand(
            P0,
            sorcery(
                "Test Dancers",
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .any_of(vec![of(Color::White), of(Color::Green)]),
                    max: Amount::Fixed(2),
                    together: vec![Together::EachMatchesADifferent(vec![
                        of(Color::White),
                        of(Color::Green),
                    ])],
                    destination: CardDestination::Graveyard,
                },
            ),
        )
        .library(P0, &[SAVANNAH_LIONS, SERRA_ANGEL, BEAR_CUB])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Dancers", vec![]));
    let lib = s.player(P0).library.clone();
    let (lions, angel, bear) = (lib[0], lib[1], lib[2]);
    assert_eq!(candidates(&s).len(), 3);
    assert!(
        act_result(&s, vec![lions, angel]).is_err(),
        "two white cards fill only the white description"
    );
    let s = choose(&s, P0, vec![angel, bear]);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(searched(&s).len(), 1, "a single search");
    assert!(shuffled(&s, P0));
}

fn act_result(s: &GameState, objects: Vec<ObjectId>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    )
}

/// "Search your library for up to four land cards with different names and
/// reveal them. An opponent chooses two of those cards. Put the chosen
/// cards into your graveyard and the rest onto the battlefield tapped, then
/// shuffle" (rule 608.2d: another player makes the choice).
#[test]
fn an_opponent_chooses_among_the_found_cards() {
    let found = || {
        ObjectFilter::card_in_library()
            .among(Objects::named("taken"))
            .other_than(Objects::named("chosen"))
    };
    let teachings = sorcery(
        "Test Teachings",
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                min: 0,
                max: 4,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![Together::DifferentNames],
            }
            .named("taken"),
            Effect::ChooseObjects {
                chooser: PlayerRef::EachOpponent,
                filter: ObjectFilter::card_in_library().among(Objects::named("taken")),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::Matching(found()),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::PutIntoGraveyard(Objects::named("chosen")),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, teachings)
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, BEAR_CUB])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Teachings", vec![]));
    let lands: Vec<ObjectId> = s.player(P0).library[..4].to_vec();
    let s = choose(&s, P0, lands.clone());
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    let s = apply(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![lands[0], lands[1]],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert!(s.object(swamp).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// "Search your library and/or outside the game for exactly three creature
/// cards with different names, then reveal those cards. An opponent chooses
/// one of them. Put the chosen card into your hand and shuffle the rest into
/// your library."
fn search_with_outside_game() -> CardDefinition {
    sorcery(
        "outside search",
        vec![],
        Effect::search_library_and_outside_game(
            creature_card(),
            3,
            true,
            PlayerRef::EachOpponent,
            1,
        ),
    )
}

/// The pending search's options: the library's cards, then the sideboard's.
fn search_options(s: &GameState) -> (Vec<ObjectId>, Vec<usize>) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::SearchWithOutsideGame {
                    library, outside, ..
                },
            ..
        }) => (library.clone(), outside.clone()),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Rules 701.23a / 400.11b / 201.2c: cards found in the library and outside
/// the game together, each with a different name; the opponent's choice
/// goes to the hand and the rest, the outside ones included, are shuffled
/// into the library.
#[test]
fn search_the_library_and_outside_the_game_together() {
    let s = Scenario::new()
        .card_in_hand(P0, search_with_outside_game())
        .library(P0, &[BEAR_CUB, FOREST])
        .sideboard(P0, &[SERRA_ANGEL, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = cast_named(&s, "outside search", vec![]);
    let s = resolve_top(&s);
    assert_eq!(searched(&s), vec![(P0, P0)]);
    let (library, outside) = search_options(&s);
    assert_eq!(library.len(), 1, "the Bear, not the Forest");
    assert_eq!(outside, vec![0, 1, 2]);
    // The Bear from the library: the other Bear can't be found now.
    let s = option(&s, P0, 0);
    let (library, outside) = search_options(&s);
    assert!(library.is_empty());
    assert_eq!(outside, vec![0, 2]);
    // The request says what's found so far, beside what may be found now.
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let request = queries::request(&s).unwrap();
    assert_eq!(request.so_far, [queries::Shown::Object(bear)]);
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 2
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no stopping once a card is found"
    );
    let s = option(&s, P0, 0); // Serra Angel
    let s = option(&s, P0, 0); // Savannah Lions (index 2)
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChooseFoundCards { found, .. },
            ..
        }) => assert_eq!(found.len(), 3),
        other => panic!("the opponent chooses: {other:?}"),
    }
    let s = option(&s, P1, 1); // the Angel
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "Bear, Forest, Lions");
    assert_eq!(s.player(P0).sideboard.len(), 1, "the other Bear");
    assert!(shuffled(&s, P0));
}

/// Rule 701.23b: finding nothing is allowed; the library is shuffled
/// anyway. With too few different names, nothing can be found.
#[test]
fn search_with_outside_the_game_finding_nothing() {
    let s = Scenario::new()
        .card_in_hand(P0, search_with_outside_game())
        .library(P0, &[BEAR_CUB])
        .sideboard(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast_named(&s, "outside search", vec![]));
    let s = option(&s, P0, 3);
    assert!(s.pending.is_none());
    assert!(shuffled(&s, P0));
    assert_eq!(s.player(P0).sideboard.len(), 2);

    let s = Scenario::new()
        .card_in_hand(P0, search_with_outside_game())
        .library(P0, &[BEAR_CUB])
        .sideboard(P0, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let s = resolve_top(&cast_named(&s, "outside search", vec![]));
    assert!(s.pending.is_none(), "two names only");
    assert!(shuffled(&s, P0));
}

/// Rule 701.23a: "whenever an opponent searches their library" triggers
/// on the search, not on searching another player's library.
#[test]
fn searching_a_library_is_an_event() {
    let librarian = CardDefinition::creature(
        OracleId::new("test-librarian"),
        "Test Librarian",
        "{0}",
        &["Bird"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::searches_library(Who::Opponent, true),
        vec![],
        Effect::gain_life(1),
    ));
    let search = |name: &str, from: CardSource| {
        sorcery(
            name,
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from,
                filter: creature_card(),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
    };
    let s = Scenario::new()
        .permanent(P1, librarian)
        .card_in_hand(P0, search("Test Tutor", CardSource::Library))
        .card_in_hand(
            P0,
            search("Test Spy", CardSource::LibraryOf(PlayerRef::Target(0))),
        )
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    // Rule 701.23c-d: a search that finds nothing is still a search.
    let tutored = resolve_top(&cast_named(&s, "Test Tutor", vec![Target::Player(P1)]));
    assert_eq!(searched(&tutored), vec![(P0, P0)]);
    assert_eq!(tutored.stack.len(), 1, "the librarian's ability triggered");
    let spied = resolve_top(&cast_named(&s, "Test Spy", vec![Target::Player(P1)]));
    assert_eq!(searched(&spied), vec![(P0, P1)]);
    assert!(spied.stack.is_empty(), "not their own library");
}

fn in_library(s: &GameState, player: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.player(player)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .collect()
}

fn rejected_choice(s: &GameState, objects: Vec<ObjectId>) -> bool {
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

/// Rules 107.3 / 608.2h: "look at target player's hand and choose X cards
/// from it. That player discards those cards" (Mind Warp): exactly X, the
/// number computed as it resolves.
#[test]
fn choose_a_computed_number_of_cards() {
    let warp = CardDefinition::sorcery(OracleId::new("test-warp"), "Test Warp", "{X}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand(),
            min: u32::MAX,
            max: u32::MAX,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![Together::AtMost(Amount::X)],
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .card_in_hand(P0, warp)
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Warp").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { min, max, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!((*min, *max), (2, 2));
    let hand = s.player(P1).hand.clone();
    assert!(rejected_choice(&s, vec![hand[0]]), "one isn't X");
    let s = choose(&s, P0, vec![hand[0], hand[2]]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Rule 406.1: "search your library and graveyard for two cards and exile
/// the rest. Put the chosen cards on top of your library" (Doomsday): the
/// cards not chosen are exiled, and the library isn't shuffled.
#[test]
fn exile_the_rest_of_the_searched_cards() {
    let doom = sorcery(
        "Test Doom",
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Several(vec![CardSource::Library, CardSource::Graveyard]),
            filter: ObjectFilter::in_zone(FilterZone::Any),
            min: 2,
            max: 2,
            destination: CardDestination::TopOfLibrary,
            rest: RestDestination::Exile,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, doom)
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Doom", vec![]));
    let lions = in_library(&s, P0, &SAVANNAH_LIONS)[0];
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![lions, bear]);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only the sorcery itself");
    assert_eq!(s.exile.len(), 3, "two Forests and an Island");
    let mut names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    names.sort();
    assert_eq!(names, vec!["Bear Cub", "Savannah Lions"]);
    assert!(!shuffled(&s, P0));
}

/// "Reveal the top four cards of your library. Put all creature cards
/// revealed this way into your hand and the rest on the bottom of your
/// library in any order" (Brass Herald): with every candidate to be
/// chosen there's no choice to make; the rest are the top cards left.
#[test]
fn put_all_matching_revealed_cards_into_hand() {
    let herald = sorcery(
        "Test Herald",
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: creature_card(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Minus(
                        Box::new(Amount::Fixed(3)),
                        Box::new(Amount::named("taken")),
                    )),
                },
                position: LibraryPosition::BottomInAnyOrder,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, herald)
        .library(P0, &[BEAR_CUB, FOREST, SAVANNAH_LIONS, ISLAND])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Herald", vec![]));
    assert!(s.pending.is_none(), "no choice: {:?}", s.pending);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library, vec!["Island", "Forest"]);
}

/// Rules 701.23a / 401.4 / 701.24b / 701.24g: "search your library for any
/// number of creature cards, reveal them, then shuffle and put those cards
/// on top in any order" (Goblin Recruiter): the found cards stay put
/// through the search and are put on top after the shuffle, the rest of the
/// library shuffled.
#[test]
fn shuffle_then_put_the_found_cards_on_top() {
    let recruiter = sorcery(
        "Test Recruiter",
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: creature_card(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }
            .named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, recruiter)
        .library(
            P0,
            &[FOREST, ISLAND, BEAR_CUB, FOREST, SAVANNAH_LIONS, ISLAND],
        )
        .seed(7)
        .build();
    let s = resolve_top(&cast_named(&s, "Test Recruiter", vec![]));
    let bear = in_library(&s, P0, &BEAR_CUB)[0];
    let lions = in_library(&s, P0, &SAVANNAH_LIONS)[0];
    let s = choose(&s, P0, vec![bear, lions]);
    assert!(shuffled(&s, P0));
    // Rule 401.4: the order is the searcher's (the one on top first).
    let s = choose(&s, P0, vec![lions, bear]);
    let top: Vec<String> = s.player(P0).library[..2]
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(top, vec!["Savannah Lions", "Bear Cub"]);
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Rule 201.2: "for each creature you control, you may search your library
/// for a creature card with the same name as that creature" (Doubling
/// Chant): each found card is named like a different creature.
#[test]
fn search_for_cards_named_like_different_creatures() {
    let yours = ObjectFilter::creature().you_control();
    let chant = sorcery(
        "Test Chant",
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Library,
            filter: creature_card().shares(SharedQuality::Name, yours.clone()),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Battlefield,
            rest: RestDestination::ShuffleLibrary,
            together: vec![Together::EachSharesANameWithADifferent(Box::new(yours))],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, chant)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Chant", vec![]));
    assert_eq!(
        candidates(&s).len(),
        3,
        "not the Elves: nothing you control is named that"
    );
    let bears = in_library(&s, P0, &BEAR_CUB);
    let lions = in_library(&s, P0, &SAVANNAH_LIONS)[0];
    assert!(
        rejected_choice(&s, bears.clone()),
        "only one Bear Cub to match"
    );
    let s = choose(&s, P0, vec![bears[0], lions]);
    let count = |card: &OracleId| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(card))
            .count()
    };
    assert_eq!((count(&BEAR_CUB), count(&SAVANNAH_LIONS)), (2, 2));
}

/// Rules 701.23a, 701.24e: "search your library for a basic land card ...,
/// then shuffle" (Rampant Growth) searches and shuffles even an empty
/// library: the search is an event, and so is the shuffle.
#[test]
fn searching_an_empty_library_still_shuffles_it() {
    let s = Scenario::new()
        .hand(P0, &[RAMPANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(searched(&s), vec![(P0, P0)]);
    assert!(
        shuffled(&s, P0),
        "an empty library is shuffled all the same"
    );
}

/// "You may search your library for a Plains card and put it onto the
/// battlefield tapped. Then repeat this process once. If you search your
/// library this way, shuffle."
fn prospector() -> CardDefinition {
    let search = || Effect::Optional {
        effect: Box::new(
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Plains"),
                1,
                CardDestination::BattlefieldTapped,
            )
            .without_shuffle(),
        ),
    };
    sorcery(
        "Test Prospector",
        vec![],
        Effect::seq(vec![
            search(),
            search(),
            Effect::when(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Searched).by(Who::You),
                    window: Window::ThisResolution,
                },
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ),
        ]),
    )
}

fn shuffles(s: &GameState) -> usize {
    s.history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::Shuffled { .. }))
        .count()
}

/// Rules 701.23a, 701.24a: a search without "then shuffle" leaves the
/// library's order alone; searching twice and then "if you search your
/// library this way, shuffle" shuffles once.
#[test]
fn a_repeated_search_shuffles_once() {
    let s = Scenario::new()
        .card_in_hand(P0, prospector())
        .library(P0, &[PLAINS, FOREST, PLAINS, ISLAND])
        .build();
    let s = cast_named(&s, "Test Prospector", vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    let plains = candidates(&s);
    assert_eq!(plains.len(), 2);
    let s = choose(&s, P0, vec![plains[0]]);
    assert_eq!(shuffles(&s), 0, "no shuffle after the first search");
    let s = option(&s, P0, 1);
    let plains = candidates(&s);
    assert_eq!(plains.len(), 1);
    let s = choose(&s, P0, plains);
    assert!(s.pending.is_none());
    assert_eq!(searched(&s).len(), 2);
    assert_eq!(shuffles(&s), 1, "one shuffle for both searches");
    let lands = s
        .permanents()
        .filter(|o| o.controller == P0 && o.tapped)
        .count();
    assert_eq!(lands, 2);
}

/// Without a search, no shuffle: both searches declined.
#[test]
fn a_repeated_search_declined_doesnt_shuffle() {
    let s = Scenario::new()
        .card_in_hand(P0, prospector())
        .library(P0, &[PLAINS, FOREST, PLAINS, ISLAND])
        .build();
    let s = cast_named(&s, "Test Prospector", vec![]);
    let s = option(&resolve_top(&s), P0, 0);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(searched(&s).is_empty());
    assert_eq!(shuffles(&s), 0);
}

/// Rules 701.23d, 701.24e: "search your library for a card, put that card
/// into your hand, then shuffle" (a search for a quantity of cards, which
/// must find one if it can) shuffles an empty library too.
#[test]
fn searching_an_empty_library_for_a_card_still_shuffles_it() {
    let tutor = sorcery(
        "Test Tutor",
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Library,
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    );
    let s = Scenario::new().card_in_hand(P0, tutor).build();
    let s = resolve_top(&cast_named(&s, "Test Tutor", vec![]));
    assert!(s.pending.is_none());
    assert_eq!(searched(&s), vec![(P0, P0)]);
    assert!(
        shuffled(&s, P0),
        "an empty library is shuffled all the same"
    );
}

/// "Search your library, graveyard, and/or outside the game for an instant
/// or sorcery card you own, reveal it, and put it into your hand. If you
/// search your library this way, shuffle."
fn search_three_zones() -> CardDefinition {
    sorcery(
        "three zone search",
        vec![],
        Effect::search_library_graveyard_and_or_outside_game(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_type(&[CardType::Instant, CardType::Sorcery]),
        ),
    )
}

/// The pending search's options: the library's cards, the sideboard's, then
/// the graveyard's.
fn three_zone_options(s: &GameState) -> (Vec<ObjectId>, Vec<usize>, Vec<ObjectId>) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice:
                EffectChoice::SearchWithOutsideGame {
                    library,
                    outside,
                    graveyard,
                    ..
                },
            ..
        }) => (library.clone(), outside.clone(), graveyard.clone()),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Rules 701.23a / 400.11b: searching the library too, a card found in the
/// graveyard goes to the hand and the library is shuffled.
#[test]
fn search_the_library_graveyard_and_outside_the_game() {
    let s = Scenario::new()
        .card_in_hand(P0, search_three_zones())
        .library(P0, &[OPT, FOREST])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .sideboard(P0, &[NEGATE])
        .build();
    let s = resolve_top(&cast_named(&s, "three zone search", vec![]));
    // First: whether to search the library (option 0) or not (option 1).
    assert_eq!(
        queries::choice_labels(&s),
        vec![
            "Search your library, your graveyard, outside the game",
            "Search your graveyard, outside the game"
        ]
    );
    let s = option(&s, P0, 0);
    assert_eq!(searched(&s), vec![(P0, P0)]);
    let (library, outside, graveyard) = three_zone_options(&s);
    assert_eq!((library.len(), outside.len(), graveyard.len()), (1, 1, 1));
    let s = option(&s, P0, 2); // the Bolt in the graveyard
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(shuffled(&s, P0));
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Not searching the library: only the graveyard and outside the game are
/// offered, and the library isn't shuffled (or searched).
#[test]
fn search_the_graveyard_and_outside_the_game_without_the_library() {
    let s = Scenario::new()
        .card_in_hand(P0, search_three_zones())
        .library(P0, &[OPT, FOREST])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .sideboard(P0, &[NEGATE])
        .build();
    let s = resolve_top(&cast_named(&s, "three zone search", vec![]));
    let s = option(&s, P0, 1);
    assert!(searched(&s).is_empty());
    let (library, outside, graveyard) = three_zone_options(&s);
    assert_eq!((library.len(), outside.len(), graveyard.len()), (0, 1, 1));
    let s = option(&s, P0, 0); // Negate, from outside the game
    assert!(s.find_in_hand(P0, &NEGATE).is_some());
    assert!(s.player(P0).sideboard.is_empty());
    assert!(!shuffled(&s, P0));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Rules 105.2 / 608.2h: "a creature card that's exactly that many colors
/// plus one" (Evolving Door), that many counted from the sacrificed
/// creature as it last existed: a monocolored creature finds only
/// two-colored creature cards.
#[test]
fn a_search_for_a_number_of_colors_computed_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_DOOR, BEAR_CUB])
        .library(P0, &[GRIZZLY_BEARS, AEROMUNCULUS, IRIDESCENT_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let door = s.find_on_battlefield(P0, &EVOLVING_DOOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        door,
        ability_index(&s, door, "Count the colors"),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cub)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let grizzly = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let aero = find_in_library(&s, P0, &AEROMUNCULUS).unwrap();
    let angel = find_in_library(&s, P0, &IRIDESCENT_ANGEL).unwrap();
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, pick(grizzly), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, pick(angel), &ApplyFlags::NONE).is_ok());
    let s = choose(&s, P0, vec![aero]);
    exiled(&s, &AEROMUNCULUS);
}

/// Rules 105.1 / 701.23a: "search your library for an instant or sorcery
/// card that shares a color with this [permanent]": a library card is
/// compared with the source's colors.
#[test]
fn searching_for_a_card_that_shares_a_color_with_the_source() {
    let seeker = CardDefinition::creature(
        OracleId::new("test-seeker"),
        "Test Seeker",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .shares(SharedQuality::Color, ObjectFilter::attached_self()),
            1,
            CardDestination::Hand,
        ),
    ));
    let s = Scenario::new()
        .permanent(P0, seeker)
        .library(P0, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .build();
    let seeker = s.find_on_battlefield_named(P0, "Test Seeker").unwrap();
    let s = resolve_top(&activate(&s, P0, seeker, 0, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let names: Vec<&str> = candidates
                .iter()
                .map(|id| s.object(*id).unwrap().card.name.as_str())
                .collect();
            assert_eq!(names, ["Giant Growth"]);
        }
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Rules 608.2h / 113.7a: "shares a color with this [permanent]" after the
/// source has left the battlefield (sacrificed as the cost) uses it as it
/// last existed.
#[test]
fn sharing_a_color_with_a_source_that_has_left_the_battlefield() {
    let seeker = CardDefinition::creature(
        OracleId::new("test-seeker"),
        "Test Seeker",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::SacrificeThis],
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .shares(SharedQuality::Color, ObjectFilter::attached_self()),
            1,
            CardDestination::Hand,
        ),
    ));
    let s = Scenario::new()
        .permanent(P0, seeker)
        .library(P0, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .build();
    let seeker = s.find_on_battlefield_named(P0, "Test Seeker").unwrap();
    let s = resolve_top(&activate(&s, P0, seeker, 0, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            let names: Vec<&str> = candidates
                .iter()
                .map(|id| s.object(*id).unwrap().card.name.as_str())
                .collect();
            assert_eq!(names, ["Giant Growth"]);
        }
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Rules 701.23 / 101.2: "spells and abilities your opponents control can't
/// cause their controller to search their library": the opponent's search
/// finds nothing (they still shuffle); the static's controller searches
/// freely.
#[test]
fn opponents_cant_search_their_libraries() {
    let dream = CardDefinition::enchantment(OracleId::new("test-dream"), "Test Dream", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_search_own_libraries(
            Who::Opponent,
        )));
    let tutor = |id: &str| {
        CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, dream.clone())
        .card_in_hand(P1, tutor("test-tutor-a"))
        .library(P1, &[FOREST, ISLAND])
        .build();
    let card = s.find_in_hand_named(P1, "test-tutor-a").unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "no search");
    assert_eq!(s.player(P1).hand.len(), 0);
    let own = Scenario::new()
        .permanent(P0, dream)
        .card_in_hand(P0, tutor("test-tutor-b"))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let card = own.find_in_hand_named(P0, "test-tutor-b").unwrap();
    let own = resolve_top(&cast_from(&own, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(own.pending.is_some(), "its controller searches");
}

/// Rules 701.23d / 701.23b: "search your library for two cards" (no stated
/// quality) must find two when there are two or more, and as many as there
/// are when fewer; a search for cards with a stated quality may find
/// fewer.
#[test]
fn rule_701_23d_a_search_for_a_number_of_cards_finds_that_many() {
    let refuses = |s: &GameState, objects: Vec<ObjectId>| {
        apply(
            s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    let two = || Effect::search_library(ObjectFilter::card_in_library(), 2, CardDestination::Hand);
    let s = Scenario::new()
        .card_in_hand(P0, sorcery("Two Cards", vec![], two()))
        .card_in_hand(
            P0,
            sorcery(
                "Two Lands",
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    2,
                    CardDestination::Hand,
                ),
            ),
        )
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .build();
    let library = s.player(P0).library.clone();

    let found = resolve_top(&cast_named(&s, "Two Cards", vec![]));
    assert!(refuses(&found, vec![]));
    assert!(refuses(&found, vec![library[0]]));
    let found = choose(&found, P0, vec![library[0], library[1]]);
    assert_eq!(found.player(P0).library.len(), 1);

    let lands = resolve_top(&cast_named(&s, "Two Lands", vec![]));
    let lands = choose(&lands, P0, vec![]);
    assert_eq!(lands.player(P0).library.len(), 3);

    // Fewer cards than asked for: as many as there are.
    let s = Scenario::new()
        .card_in_hand(P0, sorcery("Two Cards", vec![], two()))
        .library(P0, &[FOREST])
        .build();
    let forest = s.player(P0).library[0];
    let found = resolve_top(&cast_named(&s, "Two Cards", vec![]));
    assert!(refuses(&found, vec![]));
    let found = choose(&found, P0, vec![forest]);
    assert!(found.find_in_hand(P0, &FOREST).is_some());
}

/// Rule 608.2d: "you choose from it a nonland card with mana value 3 or
/// less and a card with mana value 4 or greater. That player discards
/// those cards": as many as can be chosen, each a different description —
/// with only cheap cards, one is chosen (choosing two cheap ones isn't
/// allowed, and neither is choosing none).
#[test]
fn rule_608_2d_a_card_of_each_description_as_many_as_there_are() {
    let mind = CardDefinition::sorcery(OracleId::new("test-mind"), "Test Mind", "{0}").spell(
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
    );
    let s = Scenario::new()
        .card_in_hand(P0, mind)
        .hand(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Mind").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_hand(P1, &SAVANNAH_LIONS).unwrap();
    let choose_these = |cards: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(choose_these(vec![bears, lions]).is_err(), "both cheap");
    assert!(choose_these(vec![]).is_err(), "one can be chosen");
    let done = choose_these(vec![bears]).unwrap();
    assert!(done.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(done.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

fn search_rule(st: StaticAbility) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-search-rule"), "Search Rule", "{0}")
        .with_ability(Ability::Static(st))
}

fn tutor() -> Effect {
    Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand)
}

/// P0 holds the tutors ("search ... then shuffle", "you may search ...
/// then shuffle", "search target opponent's library ... then that player
/// shuffles") and P1 controls `rule`.
fn under_search_rule(rule: StaticAbility) -> GameState {
    Scenario::new()
        .permanent(P1, search_rule(rule))
        .card_in_hand(P0, sorcery("Tutor", vec![], tutor()))
        .card_in_hand(
            P0,
            sorcery(
                "May Tutor",
                vec![],
                Effect::Optional {
                    effect: Box::new(tutor()),
                },
            ),
        )
        .card_in_hand(
            P0,
            sorcery(
                "Counting Tutor",
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        tutor().named("found"),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::named("found"),
                        },
                    ])),
                },
            ),
        )
        .card_in_hand(
            P0,
            sorcery(
                "Opponent Tutor",
                vec![TargetSpec::opponent()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::LibraryOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ),
        )
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// Rules 701.23 / 101.2: "players can't search libraries": a search finds
/// nothing, though "then shuffle" still happens (Leonin Arbiter's
/// rulings); a "you may search" can't be chosen, so nothing is shuffled;
/// it covers every player's searches of any library, the static's
/// controller's too.
#[test]
fn rule_701_23_players_cant_search_libraries() {
    let s = under_search_rule(StaticAbility::cant_search_libraries(Who::Any));
    let tutored = resolve_top(&cast_named(&s, "Tutor", vec![]));
    assert!(tutored.pending.is_none(), "no search");
    assert!(searched(&tutored).is_empty());
    assert!(shuffled(&tutored, P0), "then shuffle");
    // "You may search ...", and one an "if you do" counts the cards of.
    for name in ["May Tutor", "Counting Tutor"] {
        let may = resolve_top(&cast_named(&s, name, vec![]));
        assert!(may.pending.is_none(), "can't choose to search: {name}");
        assert!(!shuffled(&may, P0));
    }
    let theirs = resolve_top(&cast_named(&s, "Opponent Tutor", vec![Target::Player(P1)]));
    assert!(theirs.pending.is_none(), "no search of another library");
    assert!(searched(&theirs).is_empty());
    assert!(shuffled(&theirs, P1));
}

/// Rules 116.2d / 701.23: "Any player may pay {2} for that player to
/// ignore this effect until end of turn": a special action any player may
/// take while they have priority; it lets only that player search, any
/// library, for the rest of the turn.
#[test]
fn rule_116_2d_paying_to_ignore_a_cant_search_effect() {
    let s = under_search_rule(StaticAbility::cant_search_libraries_unless_paid(
        Who::Any,
        ManaCost::parse("{2}").unwrap(),
    ));
    assert_eq!(queries::special_actions(&s, P1).len(), 1, "any player");
    let offered = queries::special_actions(&s, P0);
    assert_eq!(offered.len(), 1);
    assert_eq!(
        offered[0].description,
        "ignore its effect until end of turn"
    );
    let s = apply(
        &s,
        GameAction::TakeSpecialAction {
            player: P0,
            index: offered[0].index,
            payment: Payment::from_pool(),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.stack.is_empty(), "a special action: no stack");
    assert!(
        queries::special_actions(&s, P0).is_empty(),
        "already ignoring it"
    );
    assert_eq!(queries::special_actions(&s, P1).len(), 1);
    let tutored = resolve_top(&cast_named(&s, "Tutor", vec![]));
    assert!(tutored.pending.is_some(), "P0 searches");
    let theirs = resolve_top(&cast_named(&s, "Opponent Tutor", vec![Target::Player(P1)]));
    assert!(theirs.pending.is_some(), "any library");
    // Until end of turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(queries::special_actions(&s, P0).len(), 1);
}

/// Rules 113.1b / 701.23: "players can't search libraries this turn",
/// given to each player by a resolved spell.
#[test]
fn rule_701_23_a_player_given_cant_search_libraries() {
    let doubt = sorcery(
        "Doubt",
        vec![],
        Effect::player_gets(
            PlayerRef::EachPlayer,
            StaticAbility::cant_search_libraries(Who::You),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, doubt)
        .card_in_hand(P0, sorcery("Tutor", vec![], tutor()))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast_named(&s, "Doubt", vec![]));
    let tutored = resolve_top(&cast_named(&s, "Tutor", vec![]));
    assert!(tutored.pending.is_none(), "no search");
    assert!(shuffled(&tutored, P0));
}

/// Rule 701.23a: searching is looking and finding; where a found card goes
/// is a separate instruction. "Search target opponent's library for an
/// instant card. You may cast that card" (Knowledge Exploitation): the
/// card found stays in the library (`CardDestination::Stay`) and is cast
/// from there. It's still a search: the event is recorded, and a player
/// who can't search libraries finds nothing.
#[test]
fn a_found_card_stays_in_the_library() {
    let exploit = || {
        sorcery(
            "Test Exploit",
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::LibraryOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Instant),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::cast_any_number(Objects::named("taken"), true),
                Effect::Shuffle {
                    player: PlayerRef::Target(0),
                },
            ]),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, exploit())
        .library(P1, &[FOREST, LIGHTNING_BOLT, FOREST])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Exploit", vec![Target::Player(P1)]));
    assert_eq!(searched(&s), vec![(P0, P1)]);
    let found = candidates(&s);
    assert_eq!(found.len(), 1);
    let s = choose(&s, P0, found.clone());
    assert!(s.player(P1).library.contains(&found[0]), "found, not moved");
    let s = cast_from(&s, P0, found[0], vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.player(P1).library.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // A player who can't search libraries (rule 701.23) finds nothing.
    let s = Scenario::new()
        .card_in_hand(P0, exploit())
        .permanent(
            P1,
            CardDefinition::enchantment(OracleId::new("test-ban"), "Test Ban", "{0}").with_ability(
                Ability::Static(StaticAbility::cant_search_libraries(Who::Any)),
            ),
        )
        .library(P1, &[FOREST, LIGHTNING_BOLT, FOREST])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Exploit", vec![Target::Player(P1)]));
    assert!(s.pending.is_none() || candidates(&s).is_empty());
    assert!(searched(&s).is_empty());
}

/// Rules 701.24b, 401.4: "search your library for any number of basic land
/// cards, reveal those cards, then shuffle and put them on top" (Scouting
/// Trek): the player names them in the order they want, the first on top as
/// for every other ordering of library cards, and is told so.
#[test]
fn rule_401_4_several_found_cards_go_on_top_in_the_chosen_order() {
    let trek = sorcery(
        "Test Trek",
        vec![],
        Effect::search_library(
            ObjectFilter::basic_land_card_in_library(),
            u32::MAX,
            CardDestination::TopOfLibrary,
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, trek)
        .library(P0, &[BEAR_CUB, FOREST, BEAR_CUB, ISLAND, BEAR_CUB])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Trek", vec![]));
    let words = queries::pending_description(&s).unwrap();
    assert_eq!(
        words.text,
        "Choose any number of basic land cards to put on top of the library"
    );
    let detail = words.detail.unwrap();
    assert!(
        detail.contains("The first you choose ends up on top."),
        "{detail}"
    );
    let forest = in_library(&s, P0, &FOREST)[0];
    let island = in_library(&s, P0, &ISLAND)[0];
    let top = |order: Vec<ObjectId>| {
        let s = choose(&s, P0, order);
        assert!(shuffled(&s, P0));
        // Both players saw the cards; only the player who ordered them
        // knows which is where.
        for id in &s.player(P0).library[..2] {
            assert!(s.knows(*id, P0));
            assert!(!s.knows(*id, P1));
        }
        s.player(P0).library[..2]
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(top(vec![forest, island]), ["Forest", "Island"]);
    assert_eq!(top(vec![island, forest]), ["Island", "Forest"]);
}

/// Rules 701.23b, 701.20a: a card searched for by a stated quality is
/// revealed before it goes on top (Worldly Tutor), so both players know the
/// top card; one searched for as just "a card" (Vampiric Tutor) isn't.
#[test]
fn rule_701_23b_a_card_of_a_stated_quality_put_on_top_was_revealed() {
    let top_known_to_opponent = |filter: ObjectFilter| {
        let tutor = sorcery(
            "Test Tutor",
            vec![],
            Effect::search_library(filter, 1, CardDestination::TopOfLibrary),
        );
        let s = Scenario::new()
            .card_in_hand(P0, tutor)
            .library(P0, &[FOREST, BEAR_CUB, ISLAND])
            .build();
        let s = resolve_top(&cast_named(&s, "Test Tutor", vec![]));
        let bear = in_library(&s, P0, &BEAR_CUB)[0];
        let s = choose(&s, P0, vec![bear]);
        let top = s.player(P0).library[0];
        assert_eq!(s.object(top).unwrap().card.name, "Bear Cub");
        assert!(s.knows(top, P0));
        assert!(!s.visible_to(top, P1), "701.20a: the reveal is over");
        s.knows(top, P1)
    };
    let library = ObjectFilter::card_in_library;
    assert!(top_known_to_opponent(
        library().with_type(CardType::Creature)
    ));
    assert!(!top_known_to_opponent(library()));
}

/// Rule 608.2c: a search with nothing to find moves nothing: "that card"
/// afterwards isn't one an earlier instruction moved.
#[test]
fn a_search_with_nothing_to_find_leaves_no_card_to_refer_to() {
    let plan = sorcery(
        "Test Plan",
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::creature())),
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Exile,
            )
            .named("found"),
            Effect::ReturnToHand(Objects::named("found")),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, plan)
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Plan", vec![]));
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.exile.len(), 1);
}

/// Rule 701.20a: "look at the top three cards of your library. You may reveal
/// a creature card from among them and put it on top of your library. Put the
/// rest on the bottom": both players know the card on top, the opponent none
/// of the others. A card with no stated quality ("put one of them on top")
/// isn't revealed, nor is any when none is chosen.
#[test]
fn rule_701_20a_a_looked_at_card_of_a_stated_quality_put_in_a_hidden_zone_was_revealed() {
    let look = |from: CardSource, filter: ObjectFilter, destination| {
        let spell = sorcery(
            "Test Look",
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from,
                filter,
                min: 0,
                max: 1,
                destination,
                rest: RestDestination::Stay,
                together: vec![],
            },
        );
        let s = Scenario::new()
            .card_in_hand(P0, spell)
            .hand(P0, &[SAVANNAH_LIONS])
            .library(P0, &[FOREST, BEAR_CUB, ISLAND])
            .build();
        resolve_top(&cast_named(&s, "Test Look", vec![]))
    };
    let creature = creature_card;
    let knows = |s: &GameState, i: usize| s.knows(s.player(P0).library[i], P1);

    let s = look(
        CardSource::TopOfLibrary(3),
        creature(),
        CardDestination::TopOfLibrary,
    );
    let done = choose(&s, P0, candidates(&s));
    let top = done.player(P0).library[0];
    assert_eq!(done.object(top).unwrap().card.name, "Bear Cub");
    assert!(knows(&done, 0) && !knows(&done, 1) && !knows(&done, 2));
    assert!(!done.visible_to(top, P1), "the reveal is over");
    let none = choose(&s, P0, vec![]);
    assert!((0..3).all(|i| !knows(&none, i)));

    let s = look(
        CardSource::TopOfLibrary(3),
        ObjectFilter::card_in_library(),
        CardDestination::TopOfLibrary,
    );
    let bear = in_library(&s, P0, &BEAR_CUB)[0];
    assert!(!knows(&choose(&s, P0, vec![bear]), 0));

    // From a hand to the bottom (Vendilion Clique on yourself).
    let s = look(
        CardSource::HandOf(PlayerRef::Controller),
        creature(),
        CardDestination::BottomOfLibraryAnyOrder,
    );
    let done = choose(&s, P0, candidates(&s));
    assert!(knows(&done, 3) && !knows(&done, 0));
}

/// Tallowisp finds an Aura card with enchant creature, not one that enchants
/// something else (rule 702.5a).
#[test]
fn a_search_reads_what_an_aura_enchants() {
    let s = Scenario::new()
        .battlefield(P0, &[TALLOWISP])
        .hand(P0, &[KAMI_OF_ANCIENT_LAW])
        .library(P0, &[PACIFISM, WILD_GROWTH, FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &KAMI_OF_ANCIENT_LAW, vec![], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 1);
    let growth = find_in_library(&s, P0, &WILD_GROWTH).unwrap();
    let pacifism = find_in_library(&s, P0, &PACIFISM).unwrap();
    let pick = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(growth).is_err());
    assert!(
        pick(pacifism)
            .unwrap()
            .find_in_hand(P0, &PACIFISM)
            .is_some()
    );
}

/// "Each player [may] search their library for a basic land card, put it
/// onto the battlefield, then shuffle."
fn everyone_searches(may: bool) -> GameState {
    let find = Effect::search_library(
        ObjectFilter::basic_land_card_in_library(),
        1,
        CardDestination::Battlefield,
    );
    let effect = if may {
        Effect::each_player_may_find(PlayerRef::EachPlayer, None, find)
    } else {
        Effect::each_player_finds(PlayerRef::EachPlayer, find)
    };
    let s = Scenario::new()
        .card_in_hand(P0, sorcery("Test Everyone", vec![], effect))
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .library(P1, &[ISLAND, GRIZZLY_BEARS])
        .build();
    resolve_top(&cast_named(&s, "Test Everyone", vec![]))
}

/// Rules 101.4 / 608.2e / 701.23i: players told to search at once choose in
/// APNAP order; what the first finds is set aside, unseen (101.4a), until
/// every card moves at the same time, and only then does each shuffle.
#[test]
fn players_searching_at_once_find_their_cards_together() {
    let s = everyone_searches(false);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(!s.knows(forest, P1) && !log_names(&s, P1, "Forest"));
    assert!(!shuffled(&s, P0));
    let s = choose(&s, P1, vec![island]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(shuffled(&s, P0) && shuffled(&s, P1));
}

/// "Each player may search": one who doesn't neither finds nor shuffles.
#[test]
fn a_player_who_declines_to_search_at_once_with_others_doesnt_shuffle() {
    let s = everyone_searches(true);
    let s = option(&option(&s, P0, 0), P1, 1);
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(!shuffled(&s, P0) && shuffled(&s, P1));
}

/// Rule 614.1a: a card exiled as it's found isn't there to move with the
/// other players' cards.
#[test]
fn a_controlled_search_at_once_with_others() {
    let find = Effect::search_library(
        ObjectFilter::basic_land_card_in_library(),
        1,
        CardDestination::Battlefield,
    );
    let everyone = Effect::each_player_finds(PlayerRef::EachPlayer, find);
    let s = Scenario::new()
        .card_in_hand(P0, sorcery("Test Everyone", vec![], everyone))
        .permanent(P1, agent())
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .library(P1, &[ISLAND, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast_named(&s, "Test Everyone", vec![]));
    assert_eq!(s.decides_for(P0), P1);
    let s = choose(&s, P0, candidates(&s));
    assert_eq!(s.decides_for(P0), P0);
    exiled_playable(&s, P1, &FOREST);
    let s = choose(&s, P1, candidates(&s));
    exiled_playable(&s, P1, &FOREST);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(shuffled(&s, P0) && shuffled(&s, P1));
}

/// "You control your opponents while they're searching their libraries.
/// While an opponent is searching their library, they exile each card they
/// find. You may play those cards for as long as they remain exiled, and you
/// may spend mana as though it were mana of any color to cast them."
fn agent() -> CardDefinition {
    let opponents = |ability| {
        Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(ability),
        })
    };
    CardDefinition::enchantment(OracleId::new("test-agent"), "Test Agent", "{0}")
        .with_ability(opponents(StaticAbility::ControlledWhileSearching))
        .with_ability(opponents(StaticAbility::FoundCardsExiled))
}

/// The card in exile, which `player` may play.
fn exiled_playable(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    let id = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap();
    assert!(
        s.play_permissions
            .iter()
            .any(|p| p.card == id && p.player == player && p.any_color)
    );
    id
}

/// Rules 724.1 / 724.4 / 724.5 / 701.23a / 614.1a: the opponent is controlled
/// from when they look at their library to when they've found the cards,
/// which are exiled wherever they'd have gone; the rest of the effect
/// happens and can't find them.
#[test]
fn a_searching_player_is_controlled_and_exiles_what_they_find() {
    let tutor = |destination| {
        sorcery(
            "Tutor",
            vec![],
            Effect::seq(vec![
                Effect::search_library(creature_card(), 2, destination),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::LastCount,
                },
                Effect::draw(1),
            ]),
        )
    };
    for destination in [
        CardDestination::Battlefield,
        CardDestination::hand(),
        CardDestination::TopOfLibrary,
        CardDestination::Stay,
    ] {
        let s = Scenario::new()
            .card_in_hand(P0, tutor(destination))
            .permanent(P1, agent())
            .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND, BEAR_CUB])
            .hand(P0, &[SHOCK])
            .build();
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        let s = cast_named(&s, "Tutor", vec![]);
        assert_eq!(s.decides_for(P0), P0, "not before the search");
        assert!(!s.visible_to(shock, P1));
        let s = resolve_top(&s);
        assert_eq!(s.decides_for(P0), P1);
        assert_eq!(s.decides_for(P1), P1);
        let request = queries::request_for(&s, Some(P1)).unwrap();
        assert_eq!((request.player, request.decided_by), (P0, Some(P1)));
        let found = candidates(&s);
        assert!(found.iter().all(|id| s.visible_to(*id, P1)));
        assert!(s.visible_to(shock, P1), "and all the player sees");
        let s = choose(&s, P0, found);
        assert_eq!(s.decides_for(P0), P0, "the search is over");
        for card in [&SAVANNAH_LIONS, &BEAR_CUB] {
            exiled_playable(&s, P1, card);
        }
        assert!(shuffled(&s, P0));
        assert_eq!(s.player(P0).life, 20, "none were found, as it sees it");
        assert_eq!(s.player(P0).library.len(), 1, "it drew a card all the same");
        assert_eq!(s.player(P0).hand.len(), 2);
    }
}

/// Rules 601.3 / 609.4b: the cards are played with the usual timing and
/// costs, with mana as though of any color; the owner can't play them.
#[test]
fn cards_found_by_a_controlled_searcher_are_played_by_the_controller() {
    let tutor = sorcery(
        "Tutor",
        vec![],
        Effect::search_library(
            ObjectFilter::in_zone(FilterZone::Any),
            2,
            CardDestination::hand(),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, tutor)
        .permanent(P1, agent())
        .library(P0, &[SHOCK, FOREST])
        .mana(P1, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_named(&s, "Tutor", vec![]));
    // Rule 701.23d: two cards, no quality stated, so two are found.
    let found = candidates(&s);
    let none = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, found);
    let shock = exiled_playable(&s, P1, &SHOCK);
    let forest = exiled_playable(&s, P1, &FOREST);
    let at_p0 = vec![Target::Player(P0)];
    assert!(cast_from(&s, P0, shock, at_p0.clone(), Payment::from_pool()).is_err());
    let play_forest = GameAction::play_land(P1, forest).build();
    assert!(apply(&s, play_forest, &ApplyFlags::NONE).is_err());
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = cast_from(&s, P1, shock, at_p0, Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 18);
}

/// Rule 701.23a: cards found in other zones searched with the library are
/// exiled too; a search that leaves the library out isn't one of a library,
/// and neither is one of another player's.
#[test]
fn a_controlled_search_of_several_zones() {
    let position = Scenario::new()
        .permanent(P1, agent())
        .add_to(&quest_position());
    let choice = resolve_top(&cast_named(&position, "Test Quest", vec![]));
    assert_eq!(choice.decides_for(P0), P0);
    let bear = choice.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&option(&choice, P0, 2), P0, vec![bear]);
    exiled_playable(&s, P1, &BEAR_CUB);
    let s = option(&choice, P0, 1);
    assert_eq!(s.decides_for(P0), P0);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());

    let bribe = sorcery(
        "Bribe",
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::LibraryOf(PlayerRef::Target(0)),
            filter: creature_card(),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, bribe)
        .permanent(P1, agent())
        .library(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast_named(&s, "Bribe", vec![Target::Player(P1)]));
    assert_eq!(s.decides_for(P0), P0);
    let s = choose(&s, P0, candidates(&s));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rules 724.4 / 400.11b: the controller doesn't see the cards outside the
/// game, so only the library's are found; and a search with nothing to find
/// ends the control all the same.
#[test]
fn a_controlled_search_with_outside_the_game() {
    let seek = |count| {
        sorcery(
            "Seek",
            vec![],
            Effect::search_library_and_outside_game(
                creature_card(),
                count,
                true,
                PlayerRef::EachOpponent,
                1,
            ),
        )
    };
    let table = |count| {
        Scenario::new()
            .card_in_hand(P0, seek(count))
            .permanent(P1, agent())
            .library(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
            .sideboard(P0, &[SERRA_ANGEL])
            .build()
    };
    let s = resolve_top(&cast_named(&table(2), "Seek", vec![]));
    assert_eq!(s.decides_for(P0), P1);
    let (library, outside) = search_options(&s);
    assert_eq!((library.len(), outside.len()), (2, 0));
    let s = option(&s, P0, 0);
    assert_eq!(s.decides_for(P0), P1);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none(), "no found cards left to choose among");
    assert_eq!(s.decides_for(P0), P0);
    exiled_playable(&s, P1, &BEAR_CUB);
    exiled_playable(&s, P1, &SAVANNAH_LIONS);
    assert!(shuffled(&s, P0));

    let s = resolve_top(&cast_named(&table(3), "Seek", vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.decides_for(P0), P0);
    assert!(s.exile.is_empty());
}
