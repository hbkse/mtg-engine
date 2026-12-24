//! Rule 610.3: cards exiled "until" an event return to their previous
//! zone; 610.3d: cards exiled "until" several permanents leave, which leave
//! at the same time, return at the same time.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// Two Banisher Priests exile P1's Skyknight Squire and Bear Cub (in the
/// given order), then Wrath of God destroys both Priests at once.
fn wrath_after(first: &OracleId, second: &OracleId) -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 10)
        .battlefield(P1, &[SKYKNIGHT_SQUIRE, BEAR_CUB])
        .hand(P0, &[BANISHER_PRIEST, BANISHER_PRIEST, WRATH_OF_GOD])
        .build();
    let priests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(BANISHER_PRIEST))
        .collect();
    let mut s = s;
    for (priest, victim) in priests.iter().zip([first, second]) {
        let target = s.find_on_battlefield(P1, victim).unwrap();
        s = resolve_top(&cast_from(&s, P0, *priest, vec![], Payment::from_pool()).unwrap());
        s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
    }
    assert!(s.find_on_battlefield(P1, &SKYKNIGHT_SQUIRE).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()))
}

fn squire_counters(s: &GameState) -> u32 {
    let squire = s.find_on_battlefield(P1, &SKYKNIGHT_SQUIRE).unwrap();
    let s = resolve_top(s);
    s.object(squire)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn creatures_returning_together_see_each_other_enter() {
    // Whichever order the Priests exiled them in, the Squire and the Bear
    // Cub return together, so the Squire's "another creature you control
    // enters" triggers for the Bear Cub.
    for (a, b) in [
        (&SKYKNIGHT_SQUIRE, &BEAR_CUB),
        (&BEAR_CUB, &SKYKNIGHT_SQUIRE),
    ] {
        let s = wrath_after(a, b);
        assert!(s.find_on_battlefield(P0, &BANISHER_PRIEST).is_none());
        assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
        assert_eq!(s.stack.len(), 1, "the Squire's trigger for the Bear Cub");
        assert_eq!(squire_counters(&s), 1);
    }
}

/// A creature that, as it enters, exiles a card P1 owns in `zone` until it
/// leaves the battlefield; cast by P0, then destroyed by Wrath of God.
/// Returns the positions before and after the Wrath.
fn warden_exiles_from(zone: FilterZone) -> (GameState, GameState) {
    let warden = CardDefinition::creature(
        OracleId::new("test-warden"),
        "Warden",
        "{0}",
        &["Soldier"],
        1,
        1,
    )
    .with_ability(Ability::when_enters(Effect::seq(vec![
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: ObjectFilter::in_zone(zone).owned_by(ControllerFilter::Opponent),
            count: Amount::Fixed(1),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
        .named("chosen"),
        Effect::Exile {
            what: Objects::named("chosen"),
            until_source_leaves: true,
        },
    ])));
    let s = Scenario::new()
        .card_in_hand(P0, warden)
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .hand(P1, &[GIANT_GROWTH])
        .graveyard(P1, &[GIANT_GROWTH])
        .build();
    let card = s.find_in_hand_named(P0, "Warden").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, card, vec![], Payment::default()).unwrap(),
    ));
    assert_eq!(s.exile.len(), 1);
    let wrathed = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    (s, wrathed)
}

/// Rule 610.3: the second one-shot effect "returns the object to its
/// previous zone": a card exiled from a hand returns to its owner's hand,
/// one exiled from a graveyard to that graveyard.
#[test]
fn a_card_returns_to_the_zone_it_was_exiled_from() {
    let (exiled, returned) = warden_exiles_from(FilterZone::Hand);
    assert!(exiled.find_in_hand(P1, &GIANT_GROWTH).is_none());
    assert!(returned.find_in_hand(P1, &GIANT_GROWTH).is_some());
    assert!(returned.exile.is_empty());
    let (exiled, returned) = warden_exiles_from(FilterZone::Graveyard);
    assert!(exiled.find_in_graveyard(P1, &GIANT_GROWTH).is_none());
    assert!(returned.find_in_graveyard(P1, &GIANT_GROWTH).is_some());
    assert!(returned.exile.is_empty());
}

/// Rule 610.3: "Exile target creature you don't control until target
/// enchantment you control leaves the battlefield": it returns when that
/// other permanent leaves, not the source; 610.3a: with that permanent
/// already gone, nothing is exiled.
#[test]
fn exiled_until_another_permanent_leaves_the_battlefield() {
    let spell = CardDefinition::sorcery(OracleId::new("test-binding"), "Test Binding", "{0}")
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().opponent_controls()),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
            ],
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::Target(1),
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, spell)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-shatter"), "Test Shatter", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let anthem = s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).unwrap();
    let card = s.find_in_hand_named(P0, "Test Binding").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(anthem)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "exiled"
    );
    // The enchantment leaves: the creature returns under its owner's control.
    let shatter = s.find_in_hand_named(P0, "Test Shatter").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shatter,
            vec![Target::Object(anthem)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "returned"
    );
}

#[test]
fn exiling_until_a_permanent_that_already_left_does_nothing() {
    let spell = CardDefinition::sorcery(OracleId::new("test-binding"), "Test Binding", "{0}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
            },
        );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, spell)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Binding").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// "Exile [these] until an opponent becomes the monarch" (rule 610.3): they
/// return the next time that happens, whatever became of the source; an
/// opponent who was already the monarch doesn't return them.
#[test]
fn exiled_until_an_event_happens() {
    let spell = |name: &str, effect| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![], effect)
    };
    let s = Scenario::new()
        .monarch(P1)
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(
            P0,
            spell(
                "Oubliette",
                Effect::ExileUntilEvent {
                    what: Objects::Matching(ObjectFilter::creature()),
                    until: EventFilter::became_monarch(Who::Opponent),
                },
            ),
        )
        .card_in_hand(
            P0,
            spell("Mine", Effect::become_monarch(PlayerRef::Controller)),
        )
        .card_in_hand(
            P0,
            spell("Theirs", Effect::become_monarch(PlayerRef::EachOpponent)),
        )
        .build();
    let play = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let there = |s: &GameState| s.find_on_battlefield(P1, &BEAR_CUB).is_some();
    let s = play(&s, "Oubliette");
    assert!(!there(&s), "P1 was the monarch already");
    let s = play(&s, "Mine");
    assert!(!there(&s), "not an opponent");
    let json = serde_json::to_string(&s).unwrap();
    let s: GameState = serde_json::from_str(&json).unwrap();
    let s = play(&s, "Theirs");
    assert!(there(&s));
    assert!(s.exiled_until.is_empty());
}
