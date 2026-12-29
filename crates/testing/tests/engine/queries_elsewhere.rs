//! `queries::usable_elsewhere`: the cards outside a player's hand they can
//! use now, and what lets them (rules 601.3, 305.1, 113.6b).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::queries::{self, UsableElsewhere};
use mtg_engine::*;

const CARD: OracleId = OracleId::from_static("test-elsewhere");

/// What P0 can use from elsewhere, by name and label.
fn listed(s: &GameState) -> Vec<(String, String)> {
    queries::usable_elsewhere(s, P0)
        .into_iter()
        .map(|u| (s.object(u.object).unwrap().card.name.clone(), u.label))
        .collect()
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
        .build();
    let from = |s: &str| s.to_string();
    assert_eq!(
        listed(&s),
        [
            (from("Lightning Bolt"), from("From exile")),
            (from("Forest"), from("From exile")),
        ]
    );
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
    assert!(queries::usable_elsewhere(&s, P1).is_empty());
}
