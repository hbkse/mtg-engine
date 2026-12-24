//! Behaviour tests for the blue Planar Chaos (PLC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Aquamorph Entity: "As this creature enters or is turned face up, it
/// becomes your choice of 5/1 or 1/5." Cast face up, it enters as the
/// size chosen. Ruling: a replacement effect: it doesn't become a 0/0
/// first.
#[test]
fn aquamorph_entity_enters_as_the_size_chosen() {
    let s = Scenario::new()
        .hand(P0, &[AQUAMORPH_ENTITY])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AQUAMORPH_ENTITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Becomes { options: 2 },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    let id = s.find_on_battlefield(P0, &AQUAMORPH_ENTITY).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(1)));
}

/// Aquamorph Entity: cast face down for {3} and turned face up for its
/// morph cost {2}{U}, the size is chosen as it's turned face up. Ruling:
/// it turns face up as a creature of that size, never a 0/0.
#[test]
fn aquamorph_entity_chooses_its_size_as_it_is_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[AQUAMORPH_ENTITY])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let card = s.find_in_hand(P0, &AQUAMORPH_ENTITY).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[..3])
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert_eq!(s.power(id), Some(2));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[3..])
            })
            .build(),
    );
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = option(&s, P0, 1);
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(5)));
}

/// Tidewalker: "This creature enters with a time counter on it for each
/// Island you control."; "Vanishing"; its power and toughness are each
/// the number of time counters on it.
#[test]
fn tidewalker_counts_islands_and_shrinks() {
    let s = Scenario::new()
        .hand(P0, &[TIDEWALKER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIDEWALKER, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, &TIDEWALKER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Reality Acid: "Vanishing 3"; "When this Aura leaves the battlefield,
/// enchanted permanent's controller sacrifices it."
#[test]
fn reality_acid_takes_its_permanent_with_it() {
    let s = Scenario::new()
        .hand(P0, &[REALITY_ACID])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALITY_ACID,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let mut s = s;
    for turn in [3, 5, 7] {
        s = advance_until(&s, |s| s.turn.number == turn && !s.stack.is_empty());
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert!(s.find_on_battlefield(P0, &REALITY_ACID).is_none());
    assert!(s.object(bears).is_none(), "its controller sacrificed it");
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Aeon Chronicler: power and toughness equal the cards in your hand (in
/// every zone); suspend X—{X}{3}{U}; whenever a time counter is removed from
/// it while it's exiled, draw a card.
#[test]
fn aeon_chronicler_counts_hand_and_draws_while_suspended() {
    let s = Scenario::new()
        .battlefield(P0, &[AEON_CHRONICLER])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let c = s.find_on_battlefield(P0, &AEON_CHRONICLER).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(3), Some(3)));
    let s = Scenario::new()
        .hand(P0, &[AEON_CHRONICLER])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let card = s.find_in_hand(P0, &AEON_CHRONICLER).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        hand + 1,
        "the trigger draws (upkeep: no draw step yet)"
    );
}

/// Auramancer's Guise: +2/+2 for each Aura attached to it (itself included)
/// and vigilance.
#[test]
fn auramancers_guise_counts_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &AURAMANCERS_GUISE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Runs P0's next upkeep, resolving every trigger (declining free casts).
fn upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    let mut s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
    });
    for _ in 0..8 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            }) => option(&s, P0, 0),
            _ => resolve_top(&s),
        };
    }
    s
}

/// Body Double: "You may have this creature enter as a copy of any creature
/// card in a graveyard." It may also decline (a 0/0 that dies).
#[test]
fn body_double_copies_a_graveyard_creature_or_declines() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BODY_DOUBLE])
            .graveyard(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 5)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &BODY_DOUBLE,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Serra Angel")
        .map(|o| o.id)
        .expect("a copy of Serra Angel");
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "the card stays"
    );
    let s = resolve_top(&cast(
        &build(),
        P0,
        &BODY_DOUBLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&s, P0, vec![]));
    assert!(
        s.find_on_battlefield(P0, &BODY_DOUBLE).is_none(),
        "a 0/0 dies"
    );
}

/// Braids, Conjurer Adept: at the beginning of each player's upkeep, that
/// player may put an artifact, creature or land card from their hand onto
/// the battlefield.
#[test]
fn braids_lets_each_player_put_a_permanent_card_in_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAIDS_CONJURER_ADEPT])
        .hand(P1, &[FOREST, SHOCK])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("choice: {:?}", s.pending)
    };
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert_eq!(candidates, &vec![forest], "Shock isn't eligible");
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Chronozoa: vanishing 3; when it dies with no time counters on it, create
/// two tokens that are copies of it; not when it dies with counters.
#[test]
fn chronozoa_leaves_two_copies_only_when_it_vanishes() {
    let s = Scenario::new()
        .hand(P0, &[CHRONOZOA])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let mut s = settle(&cast(&s, P0, &CHRONOZOA, vec![], Payment::from_pool()));
    let id = bf(&s, P0, &CHRONOZOA);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 3);
    for _ in 0..3 {
        s = upkeep(&s);
    }
    assert!(s.object(id).is_none(), "vanished");
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Chronozoa")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in tokens {
        assert!(s.object(t).unwrap().card.is_token);
        assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(3)));
        assert_eq!(s.object(t).unwrap().counter(&CounterKind::time()), 3);
    }
    // Killed with counters on it: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[CHRONOZOA])
        .counters(P0, &CHRONOZOA, CounterKind::time(), 2)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let z = bf(&s, P0, &CHRONOZOA);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(z)],
        Payment::from_pool(),
    ));
    assert!(s.permanents().all(|o| o.card.name != "Chronozoa"));
}

/// Dichotomancy: for each tapped nonland permanent target opponent controls,
/// search their library for a card with the same name; put those onto the
/// battlefield under your control.
#[test]
fn dichotomancy_takes_a_copy_for_each_tapped_permanent() {
    let s = Scenario::new()
        .hand(P0, &[DICHOTOMANCY])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = cast(
        &s,
        P0,
        &DICHOTOMANCY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.iter().copied().take(1).collect()),
            _ => break,
        };
    }
    let mine: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.card.name.clone())
        .collect();
    assert_eq!(
        mine,
        vec!["Grizzly Bears".to_string()],
        "one Bears, no Forest or Giant"
    );
}

/// Dismal Failure: counter target spell; its controller discards a card.
#[test]
fn dismal_failure_counters_and_makes_its_controller_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK, FOREST])
        .hand(P0, &[DISMAL_FAILURE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISMAL_FAILURE,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "countered");
    let s = if s.pending.is_some() {
        let forest = s.find_in_hand(P1, &FOREST).unwrap();
        choose(&s, P1, vec![forest])
    } else {
        s
    };
    assert!(s.player(P1).hand.is_empty(), "discarded its last card");
}

/// Dreamscape Artist: "{2}{U}, {T}, Discard a card, Sacrifice a land: Search
/// for up to two basic lands onto the battlefield."
#[test]
fn dreamscape_artist_trades_a_land_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMSCAPE_ARTIST, FOREST])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND, MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let artist = bf(&s, P0, &DREAMSCAPE_ARTIST);
    let forest = bf(&s, P0, &FOREST);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, artist, "Search your library");
    let s = activate(
        &s,
        P0,
        artist,
        i,
        vec![],
        Payment {
            additional: vec![
                AdditionalCost::Discard(shock),
                AdditionalCost::Sacrifice(forest),
            ],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let mut s = resolve_top(&s);
    for _ in 0..3 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, candidates.iter().copied().take(2).collect()),
            _ => break,
        };
    }
    let lands = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name != "Dreamscape Artist")
        .count();
    assert_eq!(lands, 2, "the Forest went, two basics came");
}

/// Erratic Mutation: reveal until a nonland card; the creature gets +X/-X
/// where X is its mana value; all revealed cards go to the bottom.
#[test]
fn erratic_mutation_pumps_by_the_revealed_mana_value() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ERRATIC_MUTATION])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let mut s = cast(
        &s,
        P0,
        &ERRATIC_MUTATION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    s = resolve_top(&s);
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = &s.pending
    {
        s = choose(&s, P0, cards.clone());
    }
    assert_eq!(
        (s.power(giant), s.toughness(giant)),
        (Some(5), Some(1)),
        "Bears has mana value 2"
    );
    let lib = &s.player(P0).library;
    assert_eq!(lib.len(), 3);
    assert_eq!(
        s.object(lib[0]).unwrap().card.name,
        "Shock",
        "revealed cards went below"
    );
}

/// Jodah's Avenger: "{0}: until end of turn gets -1/-1 and gains your choice
/// of double strike, protection from red, vigilance, or shadow."
#[test]
fn jodahs_avenger_gains_the_chosen_ability() {
    let s = Scenario::new().battlefield(P0, &[JODAHS_AVENGER]).build();
    let id = bf(&s, P0, &JODAHS_AVENGER);
    let i = ability_index(&s, id, "double strike");
    let a = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    let a = option(&a, P0, 0);
    assert_eq!((a.power(id), a.toughness(id)), (Some(3), Some(3)));
    assert!(a.has_keyword(id, Keyword::DoubleStrike));
    let b = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    let b = option(&b, P0, 3);
    assert!(b.has_keyword(id, Keyword::Shadow));
    assert!(!b.has_keyword(id, Keyword::DoubleStrike));
}

/// Magus of the Bazaar: "{T}: Draw two cards, then discard three cards."
#[test]
fn magus_of_the_bazaar_loots_two_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_BAZAAR])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 20)
        .build();
    let magus = bf(&s, P0, &MAGUS_OF_THE_BAZAAR);
    let i = ability_index(&s, magus, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, magus, i, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Pongify: destroy target creature; it can't be regenerated; its controller
/// creates a 3/3 green Ape.
#[test]
fn pongify_gives_its_controller_an_ape() {
    let s = Scenario::new()
        .hand(P0, &[PONGIFY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &PONGIFY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let ape = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Ape Token")
        .map(|o| o.id)
        .expect("an Ape for its controller");
    assert_eq!((s.power(ape), s.toughness(ape)), (Some(3), Some(3)));
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P0 && o.card.name == "Ape Token"))
    );
}

/// Shaper Parasite: morph {2}{U}; when turned face up, target creature gets
/// +2/-2 or -2/+2 (chosen as it resolves).
#[test]
fn shaper_parasite_chooses_its_mode_as_it_resolves() {
    let s = Scenario::new()
        .hand(P0, &[SHAPER_PARASITE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &SHAPER_PARASITE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[..3])
            })
            .build(),
    );
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::tap(&islands[3..])
            })
            .build(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(5)));
}

/// Spellshift: counter target instant or sorcery; its controller reveals
/// until an instant or sorcery, may cast it free; then shuffles.
#[test]
fn spellshift_counters_and_lets_its_controller_cast_another() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .hand(P0, &[SPELLSHIFT])
            .library(P1, &[FOREST, LIGHTNING_BOLT, FOREST])
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let go = |cast_it: bool| {
        let s = build();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &SPELLSHIFT,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        ));
        for _ in 0..4 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CastIfAble { .. },
                    ..
                }) => {
                    if cast_it {
                        let bolt = find_in_library(&s, P1, &LIGHTNING_BOLT).unwrap();
                        cast_from(&s, P1, bolt, vec![Target::Player(P0)], free()).unwrap()
                    } else {
                        option(&s, P1, 0)
                    }
                }
                Some(Decision::TriggerTargets { .. }) => {
                    choose_targets(&s, P1, vec![Target::Player(P0)])
                }
                Some(_) => keep_all(&s),
                None => break,
            };
        }
        s
    };
    let s = go(false);
    assert_eq!(s.player(P0).life, 20, "Shock was countered");
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).library.len(), 3, "the card shuffled back");
    let s = settle(&go(true));
    assert_eq!(s.player(P0).life, 17, "Lightning Bolt cast for free");
}

/// Synchronous Sliver: all Sliver creatures have vigilance.
#[test]
fn synchronous_sliver_gives_every_sliver_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNCHRONOUS_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER, GRIZZLY_BEARS])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SYNCHRONOUS_SLIVER), Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P1, &TWO_HEADED_SLIVER), Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Vigilance));
}

/// Timebender: morph {U}; when turned face up, choose one: remove two time
/// counters from target permanent or suspended card, or put two time counters
/// on target permanent with a time counter on it or suspended card.
#[test]
fn timebender_moves_time_counters_both_ways() {
    let run = |mode: usize| {
        let s = Scenario::new()
            .hand(P0, &[TIMEBENDER])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[CHRONOZOA])
            .counters(P1, &CHRONOZOA, CounterKind::time(), 3)
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let z = bf(&s, P1, &CHRONOZOA);
        let card = s.find_in_hand(P0, &TIMEBENDER).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Morph),
                    ..Payment::tap(&islands[..3])
                })
                .build(),
        );
        let s = resolve_top(&s);
        let id = *s.battlefield.last().unwrap();
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Morph),
                    ..Payment::tap(&islands[3..])
                })
                .build(),
        );
        let s = option(&s, P0, mode);
        let s = choose_targets(&s, P0, vec![Target::Object(z)]);
        let s = settle(&s);
        s.object(z).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(run(0), 1, "two removed");
    assert_eq!(run(1), 5, "two added");
}

/// Veiling Oddity: suspend 4—{1}{U}; when the last time counter is removed
/// while it's exiled, creatures can't be blocked this turn.
#[test]
fn veiling_oddity_makes_creatures_unblockable_when_it_comes_out() {
    let s = Scenario::new()
        .exile(P0, &[VEILING_ODDITY])
        .counters(P0, &VEILING_ODDITY, CounterKind::time(), 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = upkeep(&s);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

/// Venarian Glimmer: X is chosen on cast; you choose a nonland card with mana
/// value X or less from the target player's hand; they discard it.
#[test]
fn venarian_glimmer_discards_a_card_with_mana_value_x_or_less() {
    let build = || {
        Scenario::new()
            .hand(P0, &[VENARIAN_GLIMMER])
            .hand(P1, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = cast_x(
        &build(),
        P0,
        &VENARIAN_GLIMMER,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    let s = cast_x(
        &build(),
        P0,
        &VENARIAN_GLIMMER,
        vec![Target::Player(P1)],
        1,
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.player(P1).graveyard.is_empty(), "nothing eligible");
}

/// Wistful Thinking: target player draws two cards, then discards four.
#[test]
fn wistful_thinking_draws_two_and_discards_four() {
    let s = Scenario::new()
        .hand(P0, &[WISTFUL_THINKING])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &WISTFUL_THINKING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let picks: Vec<_> = s.player(P1).hand.iter().copied().take(4).collect();
    let s = choose(&s, P1, picks);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 4);
}

/// Frozen Aether: artifacts, creatures and lands your opponents control enter
/// tapped (not yours).
#[test]
fn frozen_aether_taps_opposing_permanents_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[FROZEN_AETHER])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = play_land(&s, P1, &FOREST);
    assert!(s.object(bf(&s, P1, &FOREST)).unwrap().tapped);
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Gossamer Phantasm: flying; when it becomes the target of a spell or
/// ability, sacrifice it (by anyone, its own controller included).
#[test]
fn gossamer_phantasm_is_sacrificed_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[GOSSAMER_PHANTASM])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let ghost = bf(&s, P0, &GOSSAMER_PHANTASM);
    assert!(s.has_keyword(ghost, Keyword::Flying));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(ghost)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GOSSAMER_PHANTASM).is_none());
    assert!(s.find_in_graveyard(P0, &GOSSAMER_PHANTASM).is_some());
}

/// Merfolk Thaumaturgist: "{T}: Switch target creature's power and toughness
/// until end of turn."
#[test]
fn merfolk_thaumaturgist_switches_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_THAUMATURGIST])
        .build();
    let m = bf(&s, P0, &MERFOLK_THAUMATURGIST);
    let i = ability_index(&s, m, "Switch target creature");
    let s =
        resolve_top(&activate(&s, P0, m, i, vec![Target::Object(m)], Payment::default()).unwrap());
    assert_eq!((s.power(m), s.toughness(m)), (Some(2), Some(1)));
}

/// Ovinize: until end of turn, target creature loses all abilities and has
/// base power and toughness 0/1; modifiers still apply.
#[test]
fn ovinize_strips_abilities_and_sets_base_size() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[OVINIZE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast(
        &s,
        P0,
        &OVINIZE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Piracy Charm: islandwalk; +2/-1; target player discards a card.
#[test]
fn piracy_charm_has_three_modes() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PIRACY_CHARM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let modal = |s: &GameState, t: Target, mode: usize| {
        settle(&cast_mode(
            s,
            P0,
            &PIRACY_CHARM,
            vec![t],
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let s = build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let a = modal(&s, Target::Object(bears), 0);
    assert!(a.has_keyword(bears, Keyword::Islandwalk));
    let b = modal(&s, Target::Object(bears), 1);
    assert_eq!((b.power(bears), b.toughness(bears)), (Some(4), Some(1)));
    let c = modal(&s, Target::Player(P1), 2);
    let c = if c.pending.is_some() { keep_all(&c) } else { c };
    assert!(c.player(P1).hand.is_empty());
}

/// Riptide Pilferer: whenever it deals combat damage to a player, that player
/// discards a card.
#[test]
fn riptide_pilferer_makes_the_damaged_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPTIDE_PILFERER])
        .hand(P1, &[FOREST])
        .build();
    let r = bf(&s, P0, &RIPTIDE_PILFERER);
    let s = hit_unblocked(&s, r);
    let s = settle(&s);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert_eq!(s.player(P1).life, 19);
    assert!(s.player(P1).hand.is_empty());
}

/// Serendib Sorcerer: "{T}: Target creature other than this creature has base
/// power and toughness 0/2 until end of turn."
#[test]
fn serendib_sorcerer_shrinks_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERENDIB_SORCERER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let sorc = bf(&s, P0, &SERENDIB_SORCERER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, sorc, "0/2");
    assert!(
        activate(
            &s,
            P0,
            sorc,
            i,
            vec![Target::Object(sorc)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sorc,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(0), Some(2)));
}

/// Serra Sphinx: flying, vigilance.
#[test]
fn serra_sphinx_attacks_without_tapping() {
    let s = Scenario::new().battlefield(P0, &[SERRA_SPHINX]).build();
    let id = bf(&s, P0, &SERRA_SPHINX);
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = hit_unblocked(&s, id);
    assert_eq!(s.player(P1).life, 16);
    assert!(!s.object(id).unwrap().tapped);
}

/// Timebender with a suspended card as the target, in both modes.
#[test]
fn timebender_targets_suspended_cards() {
    let run = |mode: usize| {
        let s = Scenario::new()
            .hand(P0, &[TIMEBENDER])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .exile(P1, &[VEILING_ODDITY])
            .counters(P1, &VEILING_ODDITY, CounterKind::time(), 3)
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let v = exiled(&s, &VEILING_ODDITY);
        let card = s.find_in_hand(P0, &TIMEBENDER).unwrap();
        let s = act(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Morph),
                    ..Payment::tap(&islands[..3])
                })
                .build(),
        );
        let s = resolve_top(&s);
        let id = *s.battlefield.last().unwrap();
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id)
                .payment(Payment {
                    alternative: Some(AlternativeCost::Morph),
                    ..Payment::tap(&islands[3..])
                })
                .build(),
        );
        let s = option(&s, P0, mode);
        let s = choose_targets(&s, P0, vec![Target::Object(v)]);
        let s = settle(&s);
        s.object(v).unwrap().counter(&CounterKind::time())
    };
    assert_eq!(run(0), 1, "two removed from the suspended card");
    assert_eq!(run(1), 5, "two added to the suspended card");
}
