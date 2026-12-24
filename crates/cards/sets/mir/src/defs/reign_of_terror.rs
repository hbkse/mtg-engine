use crate::ids::REIGN_OF_TERROR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Reign of Terror: Destroy all green creatures or all white creatures. They can't be regenerated. You lose 2 life for each creature that died this way.
pub fn card() -> CardDefinition {
    let destroy = |color| {
        Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature().color(color)))
    };
    CardDefinition::sorcery(REIGN_OF_TERROR, "Reign of Terror", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChoiceOf(vec![destroy(Color::Green), destroy(Color::White)]),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(Amount::CountEvents {
                        event: EventFilter::dies(ObjectFilter::creature()),
                        window: Window::ThisResolution,
                    }),
                    2,
                ),
            },
        ]),
    )
}
