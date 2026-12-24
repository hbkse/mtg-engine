use crate::ids::ABYSSAL_NOCTURNUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;

// Abyssal Nocturnus: Whenever an opponent discards a card, this creature gets +2/+2 and gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_NOCTURNUS,
        "Abyssal Nocturnus",
        "{1}{B}{B}",
        &["Horror"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::discarded(Who::Opponent)),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::gain_keyword(Objects::This, Keyword::Fear),
            ]),
        )
        .with_text("Whenever an opponent discards a card, this creature gets +2/+2 and gains fear until end of turn."),
    )
}
