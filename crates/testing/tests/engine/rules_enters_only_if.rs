//! "If this would enter, [do something] instead. If you do, put it onto the
//! battlefield. If you don't, put it into its owner's graveyard" (rule
//! 614.1a): what doesn't enter never was on the battlefield.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const VALE: OracleId = OracleId::from_static("test-vale");
const MOX: OracleId = OracleId::from_static("test-mox");

fn land() -> ObjectFilter {
    ObjectFilter::permanent().with_type(CardType::Land)
}

/// "If this land would enter, sacrifice two untapped lands instead. ..."
fn vale() -> CardDefinition {
    CardDefinition::land(VALE, "Test Vale").with_ability(Ability::enters_only_if_you_sacrifice(
        land().tapped(false),
        2,
    ))
}

/// "If this artifact would enter, you may discard a land card instead. ..."
fn mox() -> CardDefinition {
    CardDefinition::artifact(MOX, "Test Mox", "{0}").with_ability(
        Ability::enters_only_if_you_may_discard(
            ObjectFilter::card_in_hand().with_type(CardType::Land),
        ),
    )
}

/// Gains 1 life whenever a permanent enters, 10 whenever one is put into a
/// graveyard from the battlefield, 100 whenever a card leaves your
/// graveyard.
fn witness() -> CardDefinition {
    let gains = |trigger, n| Ability::triggered(trigger, vec![], Effect::gain_life(n));
    CardDefinition::enchantment(OracleId::new("witness"), "witness", "{0}")
        .with_ability(gains(Trigger::enters(ObjectFilter::permanent()), 1))
        .with_ability(gains(Trigger::dies(ObjectFilter::permanent()), 10))
        .with_ability(gains(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own())
                    .from(FilterZone::Graveyard),
            ),
            100,
        ))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn life(s: &GameState) -> i32 {
    settle(s).player(P0).life
}

fn candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EnterOnlyIf { candidates, .. }) => candidates.clone(),
        other => panic!("expected what it takes to enter, got {other:?}"),
    }
}

/// Rule 614.13a: the choice is among the lands already there, untapped
/// ones; it isn't "you may".
#[test]
fn a_land_that_enters_only_if_two_are_sacrificed() {
    let s = Scenario::new()
        .card_in_hand(P0, vale())
        .permanent(P0, witness())
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &VALE);
    let lands = candidates(&s);
    assert_eq!(lands.len(), 3);
    for bad in [vec![], vec![lands[0]], vec![lands[0], lands[0]]] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: bad,
        };
        assert!(apply(&s, action, &ApplyFlags::default()).is_err());
    }
    let s = choose(&s, P0, lands[..2].to_vec());
    assert!(s.find_on_battlefield(P0, &VALE).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(life(&s), 20 + 1 + 20);
}

/// With exactly enough there's nothing to choose; with too few, what can be
/// is sacrificed (609.3), and the land goes to the graveyard without having
/// entered: nothing "enters" and only the sacrificed land "dies".
#[test]
fn a_land_that_doesnt_enter_never_was_on_the_battlefield() {
    let s = Scenario::new()
        .card_in_hand(P0, vale())
        .permanent(P0, witness())
        .battlefield(P0, &[FOREST, FOREST])
        .build();
    let s = play_land(&s, P0, &VALE);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &VALE).is_some());

    let s = Scenario::new()
        .card_in_hand(P0, vale())
        .permanent(P0, witness())
        .battlefield(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &VALE);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &VALE).is_none());
    assert!(s.find_in_graveyard(P0, &VALE).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(life(&s), 30);
}

/// "You may discard a land card instead": discarding is optional, and a
/// resolving spell that doesn't enter is put into the graveyard.
#[test]
fn an_artifact_that_enters_only_if_a_card_is_discarded() {
    let s = Scenario::new()
        .card_in_hand(P0, mox())
        .hand(P0, &[FOREST, BEAR_CUB])
        .permanent(P0, witness())
        .build();
    let s = resolve_top(&cast(&s, P0, &MOX, vec![], Payment::default()));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert_eq!(candidates(&s), vec![forest]);
    let paid = choose(&s, P0, vec![forest]);
    assert!(paid.find_on_battlefield(P0, &MOX).is_some());
    assert!(paid.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(life(&paid), 21);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &MOX).is_none());
    assert!(declined.find_in_graveyard(P0, &MOX).is_some());
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(life(&declined), 20);
    // Nothing to discard: not asked.
    let s = Scenario::new().card_in_hand(P0, mox()).build();
    let s = resolve_top(&cast(&s, P0, &MOX, vec![], Payment::default()));
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &MOX).is_some());
}

fn return_all() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("return all"), "return all", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Land),
        )),
    )
}

/// From a graveyard: one that enters leaves it, one that doesn't stays.
/// Two entering together each take what's left (614.12b), neither the
/// other (614.13a).
#[test]
fn cards_put_onto_the_battlefield_from_a_graveyard() {
    let start = |lands: &[OracleId]| {
        let s = Scenario::new()
            .card_in_graveyard(P0, vale())
            .card_in_graveyard(P0, vale())
            .permanent(P0, witness())
            .battlefield(P0, lands)
            .card_in_hand(P0, return_all())
            .build();
        let card = s.find_in_hand_named(P0, "return all").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let vales = |s: &GameState| {
        s.battlefield
            .iter()
            .filter(|id| face_name(s, **id) == "Test Vale")
            .count()
    };
    let s = start(&[]);
    assert!(s.pending.is_none());
    assert_eq!(vales(&s), 0);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(life(&s), 20, "neither left the graveyard");
    let s = start(&[FOREST, FOREST]);
    assert_eq!(vales(&s), 1);
    assert_eq!(life(&s), 20 + 1 + 20 + 100);
}

/// Rules 614.12 / 616.1c: a permanent entering as a copy has the ability
/// too. One that doesn't enter goes to the graveyard as itself.
#[test]
fn a_copy_of_it_enters_only_if_too() {
    let clone = OracleId::new("test-clone");
    let copier = CardDefinition::artifact(clone.clone(), "Test Clone", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Artifact),
            except: CopyExceptions::default(),
            then: None,
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, copier)
        .hand(P0, &[FOREST])
        .permanent(P0, mox())
        .permanent(P0, witness())
        .build();
    let other = s.find_on_battlefield(P0, &MOX).unwrap();
    let s = resolve_top(&cast(&s, P0, &clone, vec![], Payment::default()));
    let s = choose(&s, P0, vec![other]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(life(&s), 20);
    let card = s.find_in_graveyard(P0, &clone).unwrap();
    assert_eq!(face_name(&s, card), "Test Clone");
}

/// Rule 614.12: judged as it would exist on the battlefield: with "lands
/// lose all abilities", it enters with nothing asked.
#[test]
fn an_ability_it_wouldnt_have_isnt_asked() {
    let moon = CardDefinition::enchantment(OracleId::new("moon"), "moon", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: land(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..CharacteristicChanges::default()
            },
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, vale())
        .permanent(P0, moon)
        .build();
    let s = play_land(&s, P0, &VALE);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &VALE).is_some());
}

/// Rule 400.7: a card in a graveyard that doesn't enter never moved: it's
/// the same object, and nothing of how it was being put onto the battlefield
/// (tapped, with a counter) stays on it.
#[test]
fn a_card_that_stays_in_its_graveyard_is_the_same_object() {
    let raise = |name: &str, tapped: bool| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped,
                counters: if tapped {
                    vec![(CounterKind::Named("test".into()), Amount::Fixed(1))]
                } else {
                    vec![]
                },
            },
        )
    };
    let s = Scenario::new()
        .card_in_graveyard(P0, mox())
        .hand(P0, &[FOREST])
        .card_in_hand(P0, raise("raise tapped", true))
        .card_in_hand(P0, raise("raise", false))
        .build();
    let card = s.find_in_graveyard(P0, &MOX).unwrap();
    let cast_raise = |s: &GameState, name: &str| {
        let spell = s.find_in_hand_named(P0, name).unwrap();
        let targets = vec![Target::Object(card)];
        resolve_top(&cast_from(s, P0, spell, targets, Payment::default()).unwrap())
    };
    let s = choose(&cast_raise(&s, "raise tapped"), P0, vec![]);
    assert_eq!(s.find_in_graveyard(P0, &MOX), Some(card));
    let s = cast_raise(&s, "raise");
    let forest = candidates(&s);
    let s = choose(&s, P0, forest);
    let mox = s.object(s.find_on_battlefield(P0, &MOX).unwrap()).unwrap();
    assert!(!mox.tapped);
    assert!(mox.counters.is_empty());
}

fn yard(s: &GameState) -> Vec<String> {
    s.player(P0)
        .graveyard
        .iter()
        .map(|id| face_name(s, *id))
        .collect()
}

/// Rules 400.7 / 404.2: it never moved, so it's where it was among the
/// cards of the graveyard, not on top of them.
#[test]
fn a_card_that_stays_in_its_graveyard_keeps_its_place() {
    let raise = CardDefinition::sorcery(OracleId::new("raise"), "raise", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB])
        .card_in_graveyard(P0, mox())
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[FOREST])
        .card_in_hand(P0, raise)
        .build();
    let card = s.find_in_graveyard(P0, &MOX).unwrap();
    let spell = s.find_in_hand_named(P0, "raise").unwrap();
    let targets = vec![Target::Object(card)];
    let s = resolve_top(&cast_from(&s, P0, spell, targets, Payment::default()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert_eq!(
        yard(&s),
        ["Bear Cub", "Test Mox", "Savannah Lions", "raise"]
    );
}

/// The same for several at once, whichever of them enter, and with a card
/// put into that graveyard meanwhile (a discard) on top.
#[test]
fn cards_that_stay_in_their_graveyard_together_keep_their_places() {
    let return_all = CardDefinition::sorcery(OracleId::new("all back"), "all back", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
        )),
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, mox())
        .graveyard(P0, &[BEAR_CUB])
        .card_in_graveyard(P0, mox())
        .card_in_graveyard(P0, mox())
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[FOREST])
        .card_in_hand(P0, return_all)
        .build();
    let before = s.player(P0).graveyard.clone();
    let spell = s.find_in_hand_named(P0, "all back").unwrap();
    let start = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    // None of the three enters.
    let mut s = start.clone();
    while s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    assert_eq!(s.player(P0).graveyard[..5], before[..]);
    // The first asked about enters, for the discarded Forest; the others,
    // with nothing left to discard, stay.
    let forest = candidates(&start);
    let s = choose(&start, P0, forest);
    assert!(s.pending.is_none());
    assert_eq!(
        yard(&s),
        [
            "Bear Cub",
            "Test Mox",
            "Test Mox",
            "Savannah Lions",
            "Forest",
            "all back"
        ]
    );
}

/// "As this creature enters, exile X creature cards from your graveyard. If
/// you can't, put it into its owner's graveyard instead of onto the
/// battlefield. For each creature card exiled this way, it enters with a
/// +2/+0, +1/+1 or +0/+2 counter on it."
fn stitched() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-stitched"),
        "Stitched",
        "{X}",
        &["Zombie"],
        0,
        1,
    )
    .with_ability(Ability::enters_only_if_you_exile_from_graveyard(
        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        Amount::X,
    ))
    .with_ability(Ability::enters_with_counters_of_choice(
        vec![
            CounterKind::power_toughness(2, 0),
            CounterKind::PlusOnePlusOne,
            CounterKind::power_toughness(0, 2),
        ],
        Amount::X,
    ))
}

fn cast_stitched(x: u32) -> GameState {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST])
        .card_in_hand(P0, stitched())
        .mana(P0, ManaType::Green, x)
        .build();
    let card = s.find_in_hand_named(P0, "Stitched").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
    );
    resolve_top(&s)
}

/// Rules 614.1a / 614.12a: the cards leave the graveyard before it enters,
/// and each counter's kind is chosen on its own, the same one again if
/// wished.
#[test]
fn a_creature_that_enters_only_if_cards_are_exiled_gets_a_chosen_counter_for_each() {
    let s = cast_stitched(2);
    let Some(Decision::EnterOnlyIf {
        candidates,
        count: 2,
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3, "creature cards only");
    let two = candidates[..2].to_vec();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: two[..1].to_vec()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "exactly two"
    );
    let s = option(&option(&choose(&s, P0, two), P0, 0), P0, 0);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let it = s.find_on_battlefield_named(P0, "Stitched").unwrap();
    assert_eq!((s.power(it), s.toughness(it)), (Some(4), Some(1)));
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
}

/// "If you can't": with too few cards none is exiled, and it never enters.
#[test]
fn a_creature_whose_cards_cant_all_be_exiled_goes_to_the_graveyard() {
    let s = cast_stitched(4);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield_named(P0, "Stitched").is_none());
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert!(s.exile.is_empty());
}

/// X can be 0 (107.3m): nothing to exile, no counters.
#[test]
fn a_creature_that_exiles_no_cards_enters() {
    let s = cast_stitched(0);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield_named(P0, "Stitched").is_some());
}

/// Rules 111.13 / 704.5d: a copy of a spell for it that isn't let in ceases
/// to exist: no token on the battlefield, the stack or in the graveyard.
#[test]
fn a_turned_away_spell_copy_ceases_to_exist() {
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Twin", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(0),
    );
    let s = Scenario::new()
        .card_in_hand(P0, mox())
        .card_in_hand(P0, twin)
        .hand(P0, &[FOREST])
        .build();
    let s = cast(&s, P0, &MOX, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    let twin = s.find_in_hand_named(P0, "Twin").unwrap();
    let s = cast_from(&s, P0, twin, vec![spell], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(!candidates(&s).is_empty());
    let s = choose(&s, P0, vec![]);
    assert!(s.battlefield.is_empty());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}
