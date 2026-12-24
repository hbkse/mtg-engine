use crate::helpers::*;
use crate::ids::DEVOURER_OF_MEMORY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Devourer of Memory: Whenever one or more cards are put into your graveyard from your library, this creature gets +1/+1 until end of turn and can't be blocked this turn.
// {1}{U}{B}: Mill a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOURER_OF_MEMORY,
        "Devourer of Memory",
        "{U}{B}",
        &["Nightmare"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Graveyard)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever one or more cards are put into your graveyard from your library, this creature gets +1/+1 until end of turn and can't be blocked this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{B}")],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{1}{U}{B}: Mill a card."),
    )
}
