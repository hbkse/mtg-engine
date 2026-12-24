use crate::helpers::*;
use crate::ids::TOME_OF_LEGENDS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Tome of Legends: This artifact enters with a page counter on it.
// Whenever your commander enters or attacks, put a page counter on this artifact.
// {1}, {T}, Remove a page counter from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commander" is the commander of your deck, whoever
    // controls it (the ruling); outside a Commander game there is none.
    let your_commander = || {
        ObjectFilter::permanent()
            .commander()
            .owned_by(ControllerFilter::You)
    };
    CardDefinition::artifact(TOME_OF_LEGENDS, "Tome of Legends", "{2}")
        .with_subtypes(&["Book"])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("page"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::enters(your_commander()),
                    Trigger::attacks(your_commander()),
                ]),
                vec![],
                put_counters(Objects::This, named("page"), 1),
            )
            .with_text(
                "Whenever your commander enters or attacks, put a page counter on this artifact.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("page"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Remove a page counter from this artifact: Draw a card."),
        )
}
