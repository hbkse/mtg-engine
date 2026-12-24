use crate::helpers::*;
use crate::ids::UTOPIA_MYCON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Utopia Mycon: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// Sacrifice a Saproling: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UTOPIA_MYCON, "Utopia Mycon", "{G}", &["Fungus"], 0, 2)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("spore"), 1),
            )
            .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("spore"),
                    count: 3,
                }],
                vec![],
                Effect::create_tokens(token("fut", token_ids::SAPROLING), 1),
            )
            .with_text("Remove three spore counters from this creature: Create a 1/1 green Saproling creature token."),
        )
        .with_ability(mana_ability(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Saproling").you_control(),
            )],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
