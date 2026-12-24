use crate::helpers::*;
use crate::ids::DRAGONS_HOARD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dragon's Hoard: Whenever a Dragon you control enters, put a gold counter on this artifact.
// {T}, Remove a gold counter from this artifact: Draw a card.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONS_HOARD, "Dragon's Hoard", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Dragon").you_control()),
                vec![],
                put_counters(Objects::This, named("gold"), 1),
            )
            .with_text(
                "Whenever a Dragon you control enters, put a gold counter on this artifact.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("gold"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{T}, Remove a gold counter from this artifact: Draw a card."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
