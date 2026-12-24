//! Meld (rules 701.42 and 713.1): two meld cards exiled and put onto the
//! battlefield as one permanent with their combined back face (713.6),
//! whose mana value is the sum of its front faces' (713.5c, 202.3c), and
//! which is two cards again, each a new object, once it leaves the
//! battlefield (713.8, 400.7). Shown with Vanille, Cheerful l'Cie and Fang,
//! Fearless l'Cie, which meld into Ragnarok, Divine Deliverance.

use crate::cards;
use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Vanille and Fang (and `fang` in its place, if given) on the battlefield
/// with five lands paying {3}{B}{G}, at Vanille's first-main-phase trigger,
/// asked to pay.
fn vanille_trigger(fang: Option<CardDefinition>) -> (GameState, Vec<ObjectId>) {
    let mut sc = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[VANILLE_CHEERFUL_LCIE])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    sc = match fang {
        Some(card) => sc.permanent(P0, card),
        None => sc.battlefield(P0, &[FANG_FEARLESS_LCIE]),
    };
    let s = sc.build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    (resolve_top(&s), lands)
}

fn melded(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE)
        .expect("Ragnarok on the battlefield")
}

fn in_zone(s: &GameState, ids: &[ObjectId]) -> Vec<OracleId> {
    let mut cards: Vec<OracleId> = ids
        .iter()
        .filter_map(|id| s.object(*id).and_then(|o| o.card.oracle_id.clone()))
        .collect();
    cards.sort();
    cards
}

fn the_pair() -> Vec<OracleId> {
    let mut pair = vec![VANILLE_CHEERFUL_LCIE, FANG_FEARLESS_LCIE];
    pair.sort();
    pair
}

#[test]
fn meld_puts_the_pair_onto_the_battlefield_as_one_permanent() {
    let (s, lands) = vanille_trigger(None);
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let ragnarok = melded(&s);
    // Rules 701.42 / 701.42a: one object represented by two cards, back face up.
    let creatures: Vec<ObjectId> = s
        .permanents()
        .filter(|o| !o.card.is_land())
        .map(|o| o.id)
        .collect();
    assert_eq!(creatures, vec![ragnarok]);
    assert_eq!(in_zone(&s, &s.exile), Vec::<OracleId>::new());
    let cards: Vec<OracleId> = s
        .object(ragnarok)
        .unwrap()
        .melded
        .iter()
        .map(|c| c.oracle_id.clone().unwrap())
        .collect();
    assert_eq!(cards, vec![VANILLE_CHEERFUL_LCIE, FANG_FEARLESS_LCIE]);
    // Rule 713.5c: only the back face's characteristics.
    assert_eq!(s.power(ragnarok), Some(7));
    assert_eq!(s.toughness(ragnarok), Some(6));
    assert!(s.has_keyword(ragnarok, Keyword::Haste));
    let chars = s.characteristics(ragnarok).unwrap();
    assert_eq!(chars.name, "Ragnarok, Divine Deliverance");
    assert_eq!(chars.mana_cost, None);
    // Rules 713.5c / 202.3c: the sum of the fronts' mana values (4 + 3).
    assert_eq!(chars.mana_value(), 7);
}

#[test]
fn cards_that_are_not_a_meld_pair_stay_in_exile() {
    // Rule 701.42b: a token named Fang can't be melded; 701.42c: the two
    // stay in exile (the token ceases to exist there, 704.5d).
    let mut token = cards::card(&FANG_FEARLESS_LCIE).unwrap();
    token.is_token = true;
    let (s, lands) = vanille_trigger(Some(token));
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    assert_eq!(
        s.find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE),
        None
    );
    assert_eq!(s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE), None);
    assert!(in_zone(&s, &s.exile).contains(&VANILLE_CHEERFUL_LCIE));
}

#[test]
fn a_melded_permanent_that_dies_is_two_cards_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[MURDER])
        .build();
    let ragnarok = melded(&s);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Rules 713.8 / 400.7: one permanent left, two cards arrived.
    let mut expected = the_pair();
    expected.push(MURDER);
    expected.sort();
    assert_eq!(in_zone(&s, &s.player(P0).graveyard), expected);
    // Rule 713.8e: one object left the battlefield ("whenever a creature
    // dies" sees one death), and two cards were put into the graveyard.
    let left = s
        .history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::ZoneChange { .. }) && e.left_battlefield())
        .count();
    assert_eq!(left, 1);
    let to_graveyard = s
        .history
        .this_turn
        .iter()
        .filter(|e| {
            matches!(
                e,
                GameEvent::ZoneChange {
                    to: Zone::Graveyard(_),
                    from: Zone::Battlefield,
                    ..
                }
            )
        })
        .count();
    assert_eq!(to_graveyard, 2);
}

#[test]
fn a_melded_permanent_bounced_is_two_cards_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[UNSUMMON])
        .build();
    let ragnarok = melded(&s);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(in_zone(&s, &s.player(P0).hand), the_pair());
    for card in ["Ragnarok, Divine Deliverance", "Fang"] {
        assert!(log_names(&s, P1, card), "everyone saw {card} go");
    }
    assert_eq!(
        s.find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE),
        None
    );
}

#[test]
fn a_melded_permanent_put_on_top_of_its_library_is_ordered_by_its_owner() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .mana(P1, ManaType::Blue, 3)
        .hand(P1, &[TIME_EBB])
        .active_player(P1)
        .unknown_library(P0, 3)
        .build();
    let ragnarok = melded(&s);
    let s = cast(
        &s,
        P1,
        &TIME_EBB,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Rule 713.8a: the owner (not the spell's controller) orders them.
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::OrderCards { cards, bottom },
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected the owner to order the two cards, got {:?}",
            s.pending
        );
    };
    assert_eq!(player, P0);
    assert!(!bottom);
    let fang = *cards
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id == Some(FANG_FEARLESS_LCIE))
        .unwrap();
    let vanille = *cards.iter().find(|id| **id != fang).unwrap();
    let s = choose(&s, P0, vec![fang, vanille]);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(library[0], fang);
    assert_eq!(library[1], vanille);
}

/// Rules 713.8 / 713.8a: "put it into its owner's library second from the
/// top": both cards are there, in their owner's order.
#[test]
fn a_melded_permanent_put_second_from_the_top_is_two_cards_there() {
    let bury = CardDefinition::sorcery(OracleId::new("test-bury"), "Test Bury", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::NthFromTop(2),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .card_in_hand(P0, bury)
        .library(P0, &[FOREST, SWAMP])
        .build();
    let spell = s.player(P0).hand[0];
    let targets = vec![Target::Object(melded(&s))];
    let s = resolve_top(&cast_from(&s, P0, spell, targets, Payment::default()).unwrap());
    let Some(Decision::OrderLibraryCards { cards, names, .. }) = &s.pending else {
        panic!("expected the order, got {:?}", s.pending);
    };
    let fang = names.iter().position(|n| n.starts_with("Fang")).unwrap();
    let s = choose(&s, P0, vec![cards[fang], cards[1 - fang]]);
    let library: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .map(|c| face_name(&s, *c))
        .collect();
    assert_eq!(
        library,
        [
            "Forest",
            "Fang, Fearless l'Cie",
            "Vanille, Cheerful l'Cie",
            "Swamp"
        ]
    );
}

#[test]
fn an_instruction_that_moves_a_melded_permanent_finds_both_cards() {
    // Rule 713.8c: "return that card" after exiling it returns both
    // cards, each a permanent of its own front face up.
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[CLOUDSHIFT])
        .build();
    let ragnarok = melded(&s);
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(ragnarok)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    // Vanille's enter trigger (mill two, return a permanent card) may ask.
    s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    assert!(s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE).is_some());
    assert!(s.find_on_battlefield(P0, &FANG_FEARLESS_LCIE).is_some());
    assert_eq!(
        s.find_on_battlefield(P0, &RAGNAROK_DIVINE_DELIVERANCE),
        None
    );
}

#[test]
fn a_copy_of_a_melded_permanent_has_mana_value_zero() {
    // Rules 713.5c / 202.3c.
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .mana(P0, ManaType::Blue, 4)
        .hand(P0, &[CLONE])
        .build();
    let s = cast(&s, P0, &CLONE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let ragnarok = melded(&s);
    let s = choose(&s, P0, vec![ragnarok]);
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| {
            o.id != ragnarok
                && s.characteristics(o.id)
                    .is_some_and(|c| c.name == "Ragnarok, Divine Deliverance")
        })
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1, "{:?}", s.pending);
    assert_eq!(s.characteristics(copies[0]).unwrap().mana_value(), 0);
    assert_eq!(s.characteristics(ragnarok).unwrap().mana_value(), 7);
}

#[test]
fn a_combined_back_face_exists_only_as_a_melded_permanent() {
    // Rule 713.1b: not in a deck, nor (in a set-up position) anywhere but
    // the battlefield.
    assert!(cards::deck(&[RAGNAROK_DIVINE_DELIVERANCE]).is_err());
    let hand = std::panic::catch_unwind(|| {
        Scenario::new()
            .hand(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
            .build()
    });
    assert!(hand.is_err());
    let spec: mtg_engine::scenario::ScenarioSpec = serde_json::from_value(serde_json::json!({
        "zones": [{ "player": 0, "zone": "graveyard", "cards": [RAGNAROK_DIVINE_DELIVERANCE.to_string()] }]
    }))
    .unwrap();
    assert!(spec.to_scenario().is_err());
}

#[test]
fn a_card_name_may_be_a_combined_back_face() {
    // Rules 201.4e / 713.9.
    assert_eq!(
        cards::card_name("ragnarok, divine deliverance").as_deref(),
        Some("Ragnarok, Divine Deliverance")
    );
}

#[test]
fn a_melded_permanent_is_saved_with_both_cards_by_reference() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .build();
    let ragnarok = melded(&s);
    let json = serde_json::to_value(&s).unwrap();
    let object = json["objects"][ragnarok.0.to_string()].clone();
    assert_eq!(
        object["melded"],
        serde_json::json!([
            { "oracle_id": VANILLE_CHEERFUL_LCIE.to_string() },
            { "oracle_id": FANG_FEARLESS_LCIE.to_string() },
        ])
    );
    assert_eq!(
        object["card"],
        serde_json::json!({ "oracle_id": RAGNAROK_DIVINE_DELIVERANCE.to_string() })
    );
    let back: GameState = serde_json::from_value(json).unwrap();
    assert_eq!(back, s);
}

#[test]
fn the_board_view_shows_a_melded_permanents_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .build();
    let ragnarok = melded(&s);
    let view = queries::board_view(&s);
    assert_eq!(
        view[&ragnarok.0].melded,
        vec![VANILLE_CHEERFUL_LCIE, FANG_FEARLESS_LCIE]
    );
}

/// A test enchantment: "Whenever a land card is put into your graveyard
/// from anywhere, you gain 1 life. Whenever a creature dies, you gain 10
/// life."
fn land_and_death_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-meld-watcher"), "Meld Watcher", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Any)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Graveyard)
                                .with_type(CardType::Land)
                                .you_own(),
                        ),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text(
                "Whenever a land card is put into your graveyard from anywhere, you gain 1 life.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::gain_life(10),
            )
            .with_text("Whenever a creature dies, you gain 10 life."),
        )
}

#[test]
fn a_melded_permanent_dying_is_one_death_and_two_cards_put_into_the_graveyard() {
    // Rules 713.8 / 713.8e: Titania, Gaea Incarnate (Titania, Voice of
    // Gaea and Argoth, Sanctum of Nature) dies: one creature died, and a
    // land card (Argoth) was put into the graveyard from anywhere.
    let s = Scenario::new()
        .battlefield(P0, &[TITANIA_GAEA_INCARNATE, FOREST])
        .permanent(P0, land_and_death_watcher())
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let titania = s.find_on_battlefield(P0, &TITANIA_GAEA_INCARNATE).unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(titania)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "one death and one land card");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 31);
    assert!(s.find_in_graveyard(P0, &ARGOTH_SANCTUM_OF_NATURE).is_some());
    assert!(s.find_in_graveyard(P0, &TITANIA_VOICE_OF_GAEA).is_some());
}

#[test]
fn a_melded_permanent_exiled_until_a_source_leaves_returns_as_both_cards() {
    // Rules 713.8c / 610.3: both cards return, each a permanent.
    let s = Scenario::new()
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .hand(P1, &[BANISHER_PRIEST, MURDER])
        .mana(P1, ManaType::White, 3)
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .unknown_library(P0, 5)
        .build();
    let ragnarok = melded(&s);
    let s = resolve_top(&cast(
        &s,
        P1,
        &BANISHER_PRIEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P1, vec![Target::Object(ragnarok)]);
    let s = resolve_top(&s);
    assert_eq!(in_zone(&s, &s.exile), the_pair());
    let priest = s.find_on_battlefield(P1, &BANISHER_PRIEST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(priest)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.stack.is_empty() || s.pending.is_some());
    assert!(s.find_on_battlefield(P0, &VANILLE_CHEERFUL_LCIE).is_some());
    assert!(s.find_on_battlefield(P0, &FANG_FEARLESS_LCIE).is_some());
}

/// Ragnarok with an extra ability, and a free ability of P0's that does
/// `effect` to a target creature.
fn ragnarok_with(ability: Ability, effect: Effect) -> (GameState, ObjectId, ObjectId) {
    let rod = CardDefinition::artifact(OracleId::new("test-rod"), "Test Rod", "{1}").with_ability(
        Ability::activated(vec![], vec![TargetSpec::creature()], effect),
    );
    let mut s = Scenario::new()
        .permanent(P0, rod)
        .battlefield(P0, &[RAGNAROK_DIVINE_DELIVERANCE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ragnarok = melded(&s);
    let o = s.object_mut(ragnarok).unwrap();
    o.card = std::sync::Arc::new((*o.card).clone().with_ability(ability));
    let rod = s.find_on_battlefield_named(P0, "Test Rod").unwrap();
    (s, ragnarok, rod)
}

fn use_rod(s: &GameState, rod: ObjectId, on: ObjectId) -> GameState {
    let targets = vec![Target::Object(on)];
    resolve_stack(&resolve_top(
        &activate(s, P0, rod, 0, targets, Payment::default()).unwrap(),
    ))
}

/// Rule 713.8c: an ability that finds the card a melded permanent became as
/// it died ("return it to the battlefield", undying, 702.93a) finds both,
/// and does the same to each.
#[test]
fn undying_returns_both_cards_of_a_melded_permanent() {
    let (s, ragnarok, rod) = ragnarok_with(Ability::undying(), Effect::Destroy(Objects::Target(0)));
    let s = use_rod(&s, rod, ragnarok);
    for card in the_pair() {
        let id = s.find_on_battlefield(P0, &card).expect("it returned");
        assert_eq!(
            s.object(id)
                .unwrap()
                .counters
                .get(&CounterKind::PlusOnePlusOne),
            Some(&1)
        );
    }
}

/// Rules 713.8c / 400.7e: "when this dies, return it to its owner's hand"
/// ("this", not what the ability triggered on) finds both cards too.
#[test]
fn when_this_dies_return_it_to_hand_returns_both_cards() {
    let (s, ragnarok, rod) = ragnarok_with(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ReturnToHand(Objects::This),
        ),
        Effect::Destroy(Objects::Target(0)),
    );
    let s = use_rod(&s, rod, ragnarok);
    assert_eq!(in_zone(&s, &s.player(P0).hand), the_pair());
}

/// Rules 713.8c / 400.7j: "exile target creature, then return that card to
/// the battlefield" returns both.
#[test]
fn exile_then_return_that_target_returns_both_cards() {
    let (s, ragnarok, rod) = ragnarok_with(
        Ability::Keyword(Keyword::Haste),
        Effect::Sequence(vec![
            Effect::exile(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(0)),
        ]),
    );
    let s = use_rod(&s, rod, ragnarok);
    assert_eq!(in_zone(&s, &s.player(P0).hand), the_pair());
}

/// Rules 713.8c / 713.8e: what asks about the permanent itself still sees
/// one, as it last existed: "when this dies, you gain life equal to its
/// power" counts Ragnarok's 7 once and neither card's own.
#[test]
fn what_a_dead_melded_permanent_was_is_counted_once() {
    let (s, ragnarok, rod) = ragnarok_with(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        ),
        Effect::Destroy(Objects::Target(0)),
    );
    let s = use_rod(&s, rod, ragnarok);
    assert_eq!(s.player(P0).life, 27);
}

/// Rules 713.8c / 603.7c: a delayed ability that finds the card later, once
/// the turn it died in is over ("at the beginning of the next upkeep, return
/// it to the battlefield"), finds both as well.
#[test]
fn a_delayed_return_on_a_later_turn_finds_both_cards() {
    let (s, ragnarok, rod) = ragnarok_with(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::delayed(
                mtg_engine::state::DelayedAt::NextUpkeep,
                Effect::ReturnToHand(Objects::Triggering),
            ),
        ),
        Effect::Destroy(Objects::Target(0)),
    );
    let s = use_rod(&s, rod, ragnarok);
    assert_eq!(in_zone(&s, &s.player(P0).graveyard), the_pair());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert_eq!(in_zone(&s, &s.player(P0).hand), the_pair());
}
