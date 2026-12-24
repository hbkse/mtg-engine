use crate::ids::GALLIA_OF_THE_ENDLESS_DANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Gallia of the Endless Dance: Haste
// Other Satyrs you control get +1/+1 and have haste.
// Whenever you attack with three or more creatures, you may discard a card at random. If you do, draw two cards.
pub fn card() -> CardDefinition {
    let other_satyrs = || {
        ObjectFilter::permanent()
            .subtype("Satyr")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        GALLIA_OF_THE_ENDLESS_DANCE,
        "Gallia of the Endless Dance",
        "{R}{G}",
        &["Satyr"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::anthem(other_satyrs(), 1, 1))
    .with_ability(Ability::grant(other_satyrs(), Keyword::Haste))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 3),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DiscardAtRandom {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Discarded),
                            window: Window::ThisResolution,
                        },
                        Effect::draw(2),
                    ),
                ])),
            },
        )
        .with_text("Whenever you attack with three or more creatures, you may discard a card at random. If you do, draw two cards."),
    )
}
