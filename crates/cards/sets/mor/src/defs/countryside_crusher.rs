use crate::helpers::*;
use crate::ids::COUNTRYSIDE_CRUSHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::*;

// Countryside Crusher: At the beginning of your upkeep, reveal the top card of your library. If it's a land card, put it into your graveyard and repeat this process.
// Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let land_card = || ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land);
    CardDefinition::creature(COUNTRYSIDE_CRUSHER, "Countryside Crusher", "{1}{R}{R}", &["Giant", "Warrior"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::RepeatWhile {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: land_card(),
                            },
                            // A zone move, not a mill (701.13).
                            Effect::PutIntoGraveyard(top()),
                        ),
                    ])),
                    // Repeat if a land was put into your graveyard this pass.
                    condition: Condition::Happened {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Library)
                            .to(FilterZone::Graveyard)
                            .object(land_card()),
                        window: Window::ThisProcess,
                    },
                },
            )
            .with_text("At the beginning of your upkeep, reveal the top card of your library. If it's a land card, put it into your graveyard and repeat this process."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(land_card().represented_by_card().you_own(), FilterZone::Any),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on this creature."),
        )
}
