//! `queries::usable_elsewhere`: the cards outside a player's hand they can
//! use now, and what lets them (rules 601.3, 305.1, 113.6b); and
//! `queries::offered_elsewhere`, those they can't use at the moment too.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, OfferedElsewhere, UsableElsewhere};
use mtg_engine::*;

const CARD: OracleId = OracleId::from_static("test-elsewhere");

/// What P0 can use from elsewhere, by name and label.
fn listed(s: &GameState) -> Vec<(String, String)> {
    queries::usable_elsewhere(s, P0)
        .into_iter()
        .map(|u| (s.object(u.object).unwrap().card.name.clone(), u.label))
        .collect()
}

/// What something lets P0 use from elsewhere, by name, label and whether
/// they can now.
fn offered(s: &GameState) -> Vec<(String, String, bool)> {
    queries::offered_elsewhere(s, P0)
        .into_iter()
        .map(|o| {
            let name = s.object(o.object).unwrap().card.name.clone();
            (name, o.label, o.now)
        })
        .collect()
}

/// [`offered`], for the test card alone.
fn one(label: &str, now: bool) -> Vec<(String, String, bool)> {
    vec![("Test Card".to_string(), label.to_string(), now)]
}

fn instant(ability: Ability) -> CardDefinition {
    CardDefinition::instant(CARD, "Test Card", "{1}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(ability)
}

fn creature(ability: Ability) -> CardDefinition {
    CardDefinition::creature(CARD, "Test Card", "{1}", &["Cat"], 1, 1).with_ability(ability)
}

/// P0 with `card` in their graveyard under two other cards, a land in hand
/// and mana for anything here.
fn buried(card: CardDefinition) -> Scenario {
    Scenario::new()
        .card_in_graveyard(P0, card)
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 9)
}

/// The keyword that lets it be cast, or activated, from the graveyard is
/// what it's labelled with; the other cards there aren't listed.
#[test]
fn a_keyword_that_works_from_the_graveyard_is_named() {
    let disturbed = creature(Ability::disturb("{2}{W}")).with_back_face(
        CardDefinition::creature(CARD, "Test Haunt", "", &["Spirit"], 2, 2)
            .with_color_indicator(&[Color::White]),
    );
    let split = CardDefinition::split_card(
        CARD,
        CardDefinition::instant(CARD, "Test Dusk", "{1}").spell(vec![], Effect::gain_life(1)),
        CardDefinition::sorcery(CARD, "Test Dawn", "{1}")
            .with_ability(Ability::aftermath())
            .spell(vec![], Effect::gain_life(2)),
    );
    for (card, label) in [
        (instant(Ability::flashback("{2}{W}")), "Flashback"),
        (instant(Ability::escape("{W}", 2)), "Escape"),
        (instant(Ability::jump_start()), "Jump-start"),
        (instant(Ability::retrace()), "Retrace"),
        (
            instant(Ability::harmonize_equal_to_mana_cost()),
            "Harmonize",
        ),
        (disturbed, "Disturb"),
        (split, "Aftermath"),
        (creature(Ability::eternalize("{3}{W}")), "Eternalize"),
        (creature(Ability::unearth("{W}")), "Unearth"),
    ] {
        let s = buried(card).build();
        let list = queries::usable_elsewhere(&s, P0);
        assert_eq!(
            list,
            vec![UsableElsewhere {
                object: s.player(P0).graveyard[0],
                zone: Zone::Graveyard(P0),
                label: label.to_string(),
            }]
        );
        assert!(queries::usable_elsewhere(&s, P1).is_empty());
    }
}

/// Rules 601.3 / 602.2: the same cards with nothing to pay for them, on
/// another player's turn, or with nothing to target are offered under the
/// same names.
#[test]
fn a_keyword_is_named_when_the_card_cant_be_used() {
    let disturbed = creature(Ability::disturb("{2}{W}")).with_back_face(
        CardDefinition::creature(CARD, "Test Haunt", "", &["Spirit"], 2, 2)
            .with_color_indicator(&[Color::White]),
    );
    let split = CardDefinition::split_card(
        CARD,
        CardDefinition::instant(CARD, "Test Dusk", "{1}").spell(vec![], Effect::gain_life(1)),
        CardDefinition::sorcery(CARD, "Test Dawn", "{1}")
            .with_ability(Ability::aftermath())
            .spell(vec![], Effect::gain_life(2)),
    );
    let targets = CardDefinition::instant(CARD, "Test Card", "{1}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{2}{W}"));
    for (card, label) in [
        (instant(Ability::flashback("{2}{W}")), "Flashback"),
        (targets, "Flashback"),
        (instant(Ability::escape("{W}", 2)), "Escape"),
        (instant(Ability::jump_start()), "Jump-start"),
        (instant(Ability::retrace()), "Retrace"),
        (
            instant(Ability::harmonize_equal_to_mana_cost()),
            "Harmonize",
        ),
        (disturbed, "Disturb"),
        (split, "Aftermath"),
        (creature(Ability::eternalize("{3}{W}")), "Eternalize"),
        (creature(Ability::unearth("{W}")), "Unearth"),
    ] {
        for step in [Step::PrecombatMain, Step::BeginningOfCombat] {
            let s = Scenario::new()
                .step(step)
                .card_in_graveyard(P0, card.clone())
                .graveyard(P0, &[BEAR_CUB])
                .build();
            let object = s.player(P0).graveyard[0];
            assert_eq!(
                queries::offered_elsewhere(&s, P0),
                vec![OfferedElsewhere {
                    object,
                    zone: Zone::Graveyard(P0),
                    label: label.to_string(),
                    now: false,
                }],
                "{step:?}"
            );
            assert!(queries::why_not(&s, P0, object).is_some());
            assert!(queries::offered_elsewhere(&s, P1).is_empty());
        }
    }
    let s = buried(instant(Ability::flashback("{2}{W}"))).build();
    assert_eq!(offered(&s), one("Flashback", true));
}

/// A card is offered for a condition that isn't met yet; not for one whose
/// time has passed.
#[test]
fn what_cant_be_used_this_turn_isnt_offered() {
    let waits = creature(Ability::CastFromGraveyardIf(
        Condition::creature_died_this_turn(),
    ));
    assert_eq!(
        offered(&buried(waits).build()),
        one("From graveyard", false)
    );

    // Rule 702.187b: only on the turn it was discarded.
    let mayhem = instant(Ability::mayhem("{W}"));
    assert!(offered(&buried(mayhem).build()).is_empty());

    // Rule 702.170d: only on a later turn than it was plotted, as a sorcery.
    let mut s = Scenario::new()
        .turn(3)
        .step(Step::BeginningOfCombat)
        .card_in_exile(P0, instant(Ability::plot("{W}")))
        .build();
    let card = s.exile[0];
    assert!(offered(&s).is_empty());
    s.object_mut(card).unwrap().plotted_turn = Some(3);
    assert!(offered(&s).is_empty());
    s.object_mut(card).unwrap().plotted_turn = Some(1);
    assert_eq!(offered(&s), one("Plotted", false));
}

/// An ability that isn't a keyword's, or an effect that lets a card be
/// played, says only where the card is; a keyword's cost that can be paid
/// there but isn't what lets it be cast isn't named.
#[test]
fn anything_else_says_where_the_card_is() {
    let returns = Ability::Activated(ActivatedAbility {
        from_graveyard: true,
        ..ActivatedAbility::new(
            vec![Cost::Mana("{W}".parse().unwrap())],
            vec![],
            Effect::gain_life(1),
        )
    });
    let s = buried(creature(returns)).build();
    assert_eq!(listed(&s), [("Test Card".into(), "From graveyard".into())]);

    let may_play = |filter: ObjectFilter| {
        CardDefinition::enchantment(OracleId::new("test-may-play"), "May Play", "{0}").with_ability(
            Ability::Static(StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter,
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
            }),
        )
    };
    let s = Scenario::new()
        .permanent(P0, may_play(ObjectFilter::card_in_exile()))
        .battlefield(P0, &[MOUNTAIN])
        .exile(P0, &[LIGHTNING_BOLT, FOREST, SERRA_ANGEL])
        .hand(P0, &[ISLAND])
        .build();
    let from = |s: &str| s.to_string();
    assert_eq!(
        listed(&s),
        [
            (from("Lightning Bolt"), from("From exile")),
            (from("Forest"), from("From exile")),
        ]
    );
    let offer = |card: &str, now| (from(card), from("From exile"), now);
    assert_eq!(
        offered(&s),
        [
            offer("Lightning Bolt", true),
            offer("Forest", true),
            offer("Serra Angel", false),
        ]
    );
    // Rule 305.2: a land once they've played one.
    let mut played = s.clone();
    let island = played.player(P0).hand[0];
    played = act(&played, GameAction::play_land(P0, island).build());
    assert!(offered(&played).contains(&offer("Forest", false)));
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEART_OF_KELD])
        .library(P0, &[FOREST, ISLAND])
        .build();
    assert_eq!(listed(&s), [(from("Forest"), from("Top of library"))]);
}

/// A card is listed only while it can be used: with the mana for it, and
/// what its cost asks for.
#[test]
fn only_what_can_be_used_now() {
    let s = Scenario::new()
        .card_in_graveyard(P0, instant(Ability::flashback("{2}{W}")))
        .mana(P0, ManaType::White, 2)
        .build();
    assert!(listed(&s).is_empty());
    let s = Scenario::new()
        .card_in_graveyard(P0, instant(Ability::escape("{W}", 2)))
        .mana(P0, ManaType::White, 2)
        .build();
    assert!(listed(&s).is_empty());
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(listed(&s).is_empty(), "a card in hand isn't elsewhere");
}

/// Rules 716.3d / 702.170d: a card in exile that went on an adventure, or
/// was plotted on an earlier turn.
#[test]
fn a_designation_in_exile_is_named() {
    let adventurer = CardDefinition::creature(CARD, "Test Card", "{1}", &["Cat"], 1, 1)
        .with_adventure(
            CardDefinition::instant(CARD, "Test Outing", "{W}")
                .with_subtypes(&["Adventure"])
                .spell(vec![], Effect::gain_life(3)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, adventurer)
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(listed(&s), [("Test Card".into(), "On an adventure".into())]);

    let mut s = Scenario::new()
        .turn(3)
        .card_in_exile(P0, instant(Ability::plot("{W}")))
        .build();
    let card = s.exile[0];
    assert!(listed(&s).is_empty());
    s.object_mut(card).unwrap().plotted_turn = Some(3);
    assert!(listed(&s).is_empty(), "not on the turn it was plotted");
    s.object_mut(card).unwrap().plotted_turn = Some(1);
    assert_eq!(listed(&s), [("Test Card".into(), "Plotted".into())]);
}

fn grants(name: &str, statics: Vec<StaticAbility>) -> CardDefinition {
    let card = CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}");
    statics
        .into_iter()
        .fold(card, |card, st| card.with_ability(Ability::Static(st)))
}

fn plays_opponents_hands() -> CardDefinition {
    grants(
        "Plays Hands",
        vec![StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }],
    )
}

/// Rules 305.1 / 601.3: the cards in an opponent's hand that an effect lets
/// a player play are listed with the others, and the opponent's only then.
#[test]
fn rule_601_3_an_opponents_hand_is_listed_while_it_can_be_played_from() {
    let with = |s: Scenario| {
        s.battlefield(P0, &[MOUNTAIN])
            .permanent(
                P1,
                grants("Open Hand", vec![StaticAbility::PlayWithHandRevealed]),
            )
            .hand(P0, &[SERRA_ANGEL])
            .hand(P1, &[LIGHTNING_BOLT, FOREST, SERRA_ANGEL])
            .build()
    };
    let s = with(Scenario::new().permanent(P0, plays_opponents_hands()));
    let from = |s: &str| s.to_string();
    assert_eq!(
        listed(&s),
        [
            (from("Lightning Bolt"), from("From opponent's hand")),
            (from("Forest"), from("From opponent's hand")),
        ]
    );
    let playable = |s: &GameState| queries::playable_cards(s, P0).cards;
    assert_eq!(playable(&s).len(), 2);
    for card in playable(&s) {
        assert_eq!(card.zone, Zone::Hand(P1));
        assert!(apply(&s, card.action, &ApplyFlags::NONE).is_ok());
    }
    let without = with(Scenario::new());
    assert!(listed(&without).is_empty() && playable(&without).is_empty());
}

/// Rule 702.170f: a card a static ability lets a player plot from the
/// library, while they can.
#[test]
fn rule_702_170f_a_card_to_plot_from_the_library_is_listed() {
    let top = || ObjectFilter::card_in_library().you_own().top_of_library();
    let plots = grants(
        "Plots",
        vec![
            StaticAbility::GrantAbility {
                filter: top(),
                ability: Box::new(Ability::plot_for_mana_cost()),
            },
            StaticAbility::MayPlot { cards: top() },
            StaticAbility::MayLookAtTopOfLibrary,
        ],
    );
    let with = |mana: u32| {
        Scenario::new()
            .permanent(P0, plots.clone())
            .library(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
            .mana(P0, ManaType::White, mana)
            .build()
    };
    let s = with(5);
    assert_eq!(
        listed(&s),
        [("Serra Angel".to_string(), "Plot".to_string())]
    );
    assert_eq!(queries::usable_elsewhere(&s, P0)[0].zone, Zone::Library(P0));
    assert!(listed(&with(4)).is_empty(), "not enough mana");
    assert_eq!(
        offered(&with(4)),
        [("Serra Angel".to_string(), "Plot".to_string(), false)]
    );
    let why = |s: &GameState| queries::why_not(s, P0, s.player(P0).library[0]);
    assert_eq!(why(&s), None);
    assert_eq!(why(&with(4)), Some("Not enough mana".to_string()));
    // Rule 702.170a: only as a sorcery.
    let mut later = s.clone();
    later.turn.step = Step::BeginningOfCombat;
    assert_eq!(
        why(&later),
        Some("Only in your main phase, with nothing on the stack".to_string())
    );
    assert!(queries::usable_elsewhere(&s, P1).is_empty());
}

/// Rule 401.2: nothing is said of the top card of a library to a player who
/// may cast it but can't look at it.
#[test]
fn rule_401_2_a_card_they_cant_see_isnt_offered() {
    let casts_the_top = |looks: bool| {
        let top = || ObjectFilter::card_in_library().you_own().top_of_library();
        let may_cast = StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: top(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        };
        let looking = looks.then_some(StaticAbility::MayLookAtTopOfLibrary);
        Scenario::new()
            .permanent(
                P0,
                grants(
                    "Casts The Top",
                    std::iter::once(may_cast).chain(looking).collect(),
                ),
            )
            .library(P0, &[SERRA_ANGEL])
            .build()
    };
    for (looks, why) in [(true, Some("Not enough mana".to_string())), (false, None)] {
        let s = casts_the_top(looks);
        assert_eq!(!offered(&s).is_empty(), looks);
        assert_eq!(queries::why_not(&s, P0, s.player(P0).library[0]), why);
    }
}
