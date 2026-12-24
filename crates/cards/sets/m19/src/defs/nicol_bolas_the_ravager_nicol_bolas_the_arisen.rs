use crate::helpers::*;
use crate::ids::NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Nicol Bolas, the Ravager: Flying
// When Nicol Bolas enters, each opponent discards a card.
// {4}{U}{B}{R}: Exile Nicol Bolas, then return him to the battlefield transformed under his owner's control. Activate only as a sorcery.
// // Nicol Bolas, the Arisen: +2: Draw two cards.
// −3: Nicol Bolas deals 10 damage to target creature or planeswalker.
// −4: Put target creature or planeswalker card from a graveyard onto the battlefield under your control.
// −12: Exile all but the bottom card of target player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
        "Nicol Bolas, the Ravager",
        "{1}{U}{B}{R}",
        &["Elder", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(Amount::Fixed(1)),
        })
        .with_text("When Nicol Bolas enters, each opponent discards a card."),
    )
    .with_ability(
        // Rules 712.11a, 602.5d; "him" is the permanent, not a card he
        // became after leaving (400.7).
        Ability::activated_sorcery(
            vec![mana("{4}{U}{B}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("{4}{U}{B}{R}: Exile Nicol Bolas, then return him to the battlefield transformed under his owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
            "Nicol Bolas, the Arisen",
            "",
            "Bolas",
            7,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Blue, Color::Black, Color::Red])
        .with_ability(Ability::loyalty(2, vec![], Effect::draw(2)).with_text("+2: Draw two cards."))
        .with_ability(
            Ability::loyalty(-3, vec![TargetSpec::creature_or_planeswalker()], Effect::damage(10, 0))
                .with_text("−3: Nicol Bolas deals 10 damage to target creature or planeswalker."),
        )
        .with_ability(
            Ability::loyalty(
                -4,
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("−4: Put target creature or planeswalker card from a graveyard onto the battlefield under your control."),
        )
        .with_ability(
            // Rule 401.1: every card of that library but its bottom one.
            Ability::loyalty(
                -12,
                vec![TargetSpec::player()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_library()
                        .owned_by(ControllerFilter::TargetPlayer(0))
                        .bottom_of_library(false),
                )),
            )
            .with_text("−12: Exile all but the bottom card of target player's library."),
        ),
    )
}
