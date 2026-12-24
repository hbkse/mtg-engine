use crate::helpers::*;
use crate::ids::VERDANT_EMBRACE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Verdant Embrace: Enchant creature
// Enchanted creature gets +3/+3 and has "At the beginning of each upkeep, create a 1/1 green Saproling creature token."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VERDANT_EMBRACE,
        "Verdant Embrace",
        "{3}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::create_tokens(token("tsp", token_ids::SAPROLING), 1),
            )
            .with_text(
                "At the beginning of each upkeep, create a 1/1 green Saproling creature token.",
            ),
        ),
    }))
}
