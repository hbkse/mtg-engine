use crate::helpers::*;
use crate::ids::ZIMONE_QUANDRIX_PRODIGY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Zimone, Quandrix Prodigy: {1}, {T}: You may put a land card from your hand onto the battlefield tapped.
// {4}, {T}: Draw a card. If you control eight or more lands, draw two cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIMONE_QUANDRIX_PRODIGY,
        "Zimone, Quandrix Prodigy",
        "{G}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{1}, {T}: You may put a land card from your hand onto the battlefield tapped."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::if_else(
                control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8),
                Effect::draw(2),
                Effect::draw(1),
            ),
        )
        .with_text(
            "{4}, {T}: Draw a card. If you control eight or more lands, draw two cards instead.",
        ),
    )
}
