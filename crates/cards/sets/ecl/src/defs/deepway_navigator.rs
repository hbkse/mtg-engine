use crate::helpers::creatures_you_control;
use crate::ids::DEEPWAY_NAVIGATOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Deepway Navigator: Flash
// When this creature enters, untap each other Merfolk you control.
// As long as you attacked with three or more Merfolk this turn, Merfolk you control get +1/+0.
pub fn card() -> CardDefinition {
    let merfolk = || ObjectFilter::permanent().subtype("Merfolk").you_control();
    CardDefinition::creature(
        DEEPWAY_NAVIGATOR,
        "Deepway Navigator",
        "{W}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Untap(Objects::Matching(merfolk().other())))
            .with_text("When this creature enters, untap each other Merfolk you control."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::new(EventKind::Attacked)
                    .by(Who::You)
                    .object(ObjectFilter::permanent().you_control().subtype("Merfolk")),
                window: Window::ThisTurn,
            },
            n: 3,
        },
        StaticAbility::ModifyPowerToughness {
            filter: merfolk(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
