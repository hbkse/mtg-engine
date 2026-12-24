use crate::ids::DREADHOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Dreadhound: When this creature enters, mill three cards.
// Whenever a creature dies or a creature card is put into a graveyard from a library, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREADHOUND, "Dreadhound", "{4}{B}{B}", &["Demon", "Dog"], 6, 6)
        .with_ability(
            Ability::when_enters(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            })
            .with_text("When this creature enters, mill three cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::dies(ObjectFilter::creature()),
                    Trigger::On(
                        EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Library)
                            .to(FilterZone::Graveyard)
                            .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
                    ),
                ]),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature dies or a creature card is put into a graveyard from a library, each opponent loses 1 life."),
        )
}
