use crate::helpers::*;
use crate::ids::EGON_GOD_OF_DEATH_THRONE_OF_DEATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Egon, God of Death: Deathtouch
// At the beginning of your upkeep, exile two cards from your graveyard. If you can't, sacrifice Egon and draw a card.
// // Throne of Death: At the beginning of your upkeep, mill a card.
// {2}{B}, {T}, Exile a creature card from your graveyard: Draw a card.
pub fn card() -> CardDefinition {
    let yard = || ObjectFilter::card_in_graveyard().you_control();
    CardDefinition::creature(
        EGON_GOD_OF_DEATH_THRONE_OF_DEATH,
        "Egon, God of Death",
        "{2}{B}",
        &["God"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(yard()),
                    n: 2,
                },
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, yard(), 2).named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                ]),
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::draw(1),
                ]),
            ),
        )
        .with_text("At the beginning of your upkeep, exile two cards from your graveyard. If you can't, sacrifice Egon and draw a card."),
    )
    .with_modal_back_face(
        CardDefinition::artifact(
            EGON_GOD_OF_DEATH_THRONE_OF_DEATH,
            "Throne of Death",
            "{B}",
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, mill a card."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}"),
                    Cost::Tap,
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}{B}, {T}, Exile a creature card from your graveyard: Draw a card."),
        ),
    )
}
